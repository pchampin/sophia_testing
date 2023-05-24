use std::error::Error;

use sophia::{
    api::{
        parser::{QuadParser, TripleParser},
        serializer::{QuadSerializer, Stringifier, TripleSerializer},
        source::{QuadSource, TripleSource},
        term::{SimpleTerm, Term},
    },
    inmem::{dataset::LightDataset, graph::LightGraph},
    turtle::{
        parser::{nq::NQuadsParser, nt::NTriplesParser, trig::TriGParser, turtle::TurtleParser},
        serializer::{
            nq::{NQuadsConfig, NQuadsSerializer},
            nt::{NTriplesConfig, NTriplesSerializer},
        },
    },
};
use sophia_testing::TestOutcome;

use crate::sophia_runner::MyEntry;

pub fn nquads_negative_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let nq_parser = NQuadsParser::new();
    match nq_parser.parse(&bytes[..]).for_each_quad(|_| c += 1) {
        Err(_) => Ok(TestOutcome::Passed),
        Ok(()) => Ok(TestOutcome::Failed(format!(
            "Expected error, instead parsed {c} triples successfully"
        ))),
    }
}

pub fn nquads_positive_c14n(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let exp = String::from_utf8(e.result_content()?.0)?;
    let quads = NQuadsParser::new()
        .with_preserve_bn_labels(true)
        .parse(&bytes[..]);
    let mut nq_stringifier =
        NQuadsSerializer::new_stringifier_with_config(NQuadsConfig::new().with_canonical(true));
    let got = nq_stringifier.serialize_quads(quads)?.to_string();
    Ok(if got == exp {
        TestOutcome::Passed
    } else {
        TestOutcome::Failed(format!("Got {got:?} instead of {exp:?}"))
    })
}

pub fn nquads_positive_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let nq_parser = NQuadsParser::new();
    match nq_parser.parse(&bytes[..]).for_each_quad(|_| c += 1) {
        Ok(()) => Ok(TestOutcome::Passed),
        Err(err) => Ok(TestOutcome::Failed(format!(
            "{err}\n(after parsing {c} triples)"
        ))),
    }
}

pub fn ntriples_negative_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let nt_parser = NTriplesParser::new();
    match nt_parser.parse(&bytes[..]).for_each_triple(|_| c += 1) {
        Err(_) => Ok(TestOutcome::Passed),
        Ok(()) => Ok(TestOutcome::Failed(format!(
            "Expected error, instead parsed {c} triples successfully"
        ))),
    }
}

pub fn ntriples_positive_c14n(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let exp = String::from_utf8(e.result_content()?.0)?;
    let triples = NTriplesParser::new()
        .with_preserve_bn_labels(true)
        .parse(&bytes[..]);
    let mut nt_stringifier =
        NTriplesSerializer::new_stringifier_with_config(NTriplesConfig::new().with_canonical(true));
    let got = nt_stringifier.serialize_triples(triples)?.to_string();
    Ok(if got == exp {
        TestOutcome::Passed
    } else {
        TestOutcome::Failed(format!("Got {got:?} instead of {exp:?}"))
    })
}

pub fn ntriples_positive_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let nt_parser = NTriplesParser::new();
    match nt_parser.parse(&bytes[..]).for_each_triple(|_| c += 1) {
        Ok(()) => Ok(TestOutcome::Passed),
        Err(err) => Ok(TestOutcome::Failed(format!(
            "{err}\n(after parsing {c} triples)"
        ))),
    }
}

pub fn trig_eval(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let trig_parser = make_trig_parser(e.action()?);
    let got = trig_parser
        .parse(&bytes[..])
        .collect_quads::<LightDataset>()?;
    let exp: LightDataset = e.result_dataset()?;
    match sophia::isomorphism::isomorphic_datasets(&got, &exp)? {
        true => Ok(TestOutcome::Passed),
        false => Ok(TestOutcome::Failed(
            "Parsed dataset does not match expected result".into(),
        )),
    }
}

pub fn trig_negative_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let trig_parser = make_trig_parser(e.action()?);
    match trig_parser.parse(&bytes[..]).for_each_quad(|_| c += 1) {
        Err(_) => Ok(TestOutcome::Passed),
        Ok(()) => Ok(TestOutcome::Failed(format!(
            "Expected error, instead parsed {c} quads successfully"
        ))),
    }
}

pub fn trig_positive_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let trig_parser = make_trig_parser(e.action()?);
    match trig_parser.parse(&bytes[..]).for_each_quad(|_| c += 1) {
        Ok(()) => Ok(TestOutcome::Passed),
        Err(err) => Ok(TestOutcome::Failed(format!(
            "{err}\n(after parsing {c} quads)"
        ))),
    }
}

pub fn turtle_eval(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let ttl_parser = make_turtle_parser(e.action()?);
    let got = ttl_parser
        .parse(&bytes[..])
        .collect_triples::<LightGraph>()?;
    let exp: LightGraph = e.result_graph()?;
    match sophia::isomorphism::isomorphic_graphs(&got, &exp)? {
        true => Ok(TestOutcome::Passed),
        false => Ok(TestOutcome::Failed(
            "Parsed graph does not match expected result".into(),
        )),
    }
}

pub fn turtle_negative_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let ttl_parser = make_turtle_parser(e.action()?);
    match ttl_parser.parse(&bytes[..]).for_each_triple(|_| c += 1) {
        Err(_) => Ok(TestOutcome::Passed),
        Ok(()) => Ok(TestOutcome::Failed(format!(
            "Expected error, instead parsed {c} triples successfully"
        ))),
    }
}

pub fn turtle_positive_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let ttl_parser = make_turtle_parser(e.action()?);
    match ttl_parser.parse(&bytes[..]).for_each_triple(|_| c += 1) {
        Ok(()) => Ok(TestOutcome::Passed),
        Err(err) => Ok(TestOutcome::Failed(format!(
            "{err}\n(after parsing {c} triples)"
        ))),
    }
}

/**********************************/

fn make_trig_parser(action: SimpleTerm) -> TriGParser {
    let base = action
        .iri()
        .map(|iriref| iriref.map_unchecked(Box::from).to_base());
    TriGParser::new().with_base(base)
}

fn make_turtle_parser(action: SimpleTerm) -> TurtleParser {
    let base = action
        .iri()
        .map(|iriref| iriref.map_unchecked(Box::from).to_base());
    TurtleParser::new().with_base(base)
}
