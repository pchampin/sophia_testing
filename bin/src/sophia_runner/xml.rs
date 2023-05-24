use std::error::Error;

use sophia::{
    api::{
        parser::TripleParser,
        source::TripleSource,
        term::{SimpleTerm, Term},
    },
    inmem::graph::LightGraph,
    iri::Iri,
    xml::parser as rdfxml,
};
use sophia_testing::TestOutcome;

use crate::sophia_runner::MyEntry;

pub fn xml_eval(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let rdf_parser = make_parser(e.action()?);
    let got = rdf_parser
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

pub fn xml_negative_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let bytes = e.action_content()?.0;
    let mut c = 0;
    let rdf_parser = make_parser(e.action()?);
    match rdf_parser.parse(&bytes[..]).for_each_triple(|_| c += 1) {
        Err(_) => Ok(TestOutcome::Passed),
        Ok(()) => Ok(TestOutcome::Failed(format!(
            "Expected error, instead parsed {c} triples successfully"
        ))),
    }
}

/**********************************/

fn make_parser(action: SimpleTerm) -> rdfxml::RdfXmlParser {
    let base = action
        .iri()
        .and_then(|iriref| Iri::new(iriref.as_str().into()).ok());
    rdfxml::RdfXmlParser { base }
}
