use std::{error::Error, sync::Arc};

use sophia::{
    api::{
        dataset::Dataset,
        ns::rdf,
        parser::QuadParser,
        serializer::{QuadSerializer, Stringifier},
        source::QuadSource,
        term::Term,
    },
    inmem::dataset::LightDataset,
    iri::Iri,
    jsonld::{
        JsonLdOptions, Jsonifier,
        json_ld::{
            syntax::{Parse, Value},
            utils::simple_json_ld_eq,
        },
        loader::FsLoader,
    },
    turtle::parser::nq,
};
use sophia_testing::TestOutcome;

use crate::{harness_loader::HarnessLoader, sophia_runner::MyEntry};

mod options;
use options::*;

pub fn jsonld_from_rdf(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let positive = match jldt_subtype(e) {
        Some('N') => false,
        Some('P') => true,
        _ => return Ok(TestOutcome::Inapplicable("Unknown test subtype".into())),
    };

    log::trace!(
        "{} Test {} {}",
        if positive { "Positive" } else { "Negative" },
        e.id().iri().unwrap(),
        e.name().unwrap_or("".into())
    );
    let (options, spec_version) = match get_options(e)? {
        Some(opts) => {
            let spec_version = opts.spec_version()?;
            (opts.into_jsonld_options()?, spec_version)
        }
        None => (JsonLdOptions::default(), None),
    };
    // let options = options.with_document_loader_closure(|| build_fs_loader(e.loader()));
    if matches!(spec_version, Some(x) if x == "json-ld-1.0") {
        return Ok(TestOutcome::Inapplicable(
            "specVersion is json-ld-1.0".into(),
        ));
    }

    // NB: we do not use e.action_dataset, because we need to preserve bnode labels
    let bytes = e.action_content()?.0;
    let nqp = nq::NQuadsParser::new().with_preserve_bn_labels(true);
    let input = match nqp.parse(&bytes[..]).collect_quads::<LightDataset>() {
        Ok(input) => input,
        Err(err) => {
            return Ok(TestOutcome::Untested(format!(
                "could not read 'action': {}",
                err
            )));
        }
    };

    let mut ser = Jsonifier::new_jsonifier_with_options(options);
    let got = ser.serialize_dataset(&input).map(|ser| ser.to_json());

    if !positive {
        if let Ok(value) = got {
            let value = value.to_string();
            return Ok(TestOutcome::Failed(format!(
                "Expected error, instead got {value}"
            )));
        } else {
            return Ok(TestOutcome::Passed);
        }
    }

    let got = got?;

    let bytes = e.result_content()?.0;
    let expected = String::from_utf8(bytes)?;
    let expected = Value::parse_str(&expected, |_| ())?.0;

    if simple_json_ld_eq(&got, &expected) {
        Ok(TestOutcome::Passed)
    } else {
        let got = got.to_string();
        eprintln!("#### {}\n", e.id().iri().unwrap());
        eprintln!("# GOT\n {got}\n");
        eprintln!("# EXP\n {expected}\n\n");
        Ok(TestOutcome::Failed(got))
    }
}

pub fn jsonld_to_rdf(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let positive = match jldt_subtype(e) {
        Some('N') => false,
        Some('P') => true,
        _ => return Ok(TestOutcome::Inapplicable("Unknown test subtype".into())),
    };

    log::trace!(
        "{} Test {} {}",
        if positive { "Positive" } else { "Negative" },
        e.id().iri().unwrap(),
        e.name().unwrap_or("".into())
    );
    let (options, spec_version, _use_jcs) = match get_options(e)? {
        Some(opts) => {
            let spec_version = opts.spec_version()?;
            let use_jcs = opts.use_jcs()?;
            (opts.into_jsonld_options()?, spec_version, use_jcs)
        }
        None => (JsonLdOptions::default(), None, false),
    };
    if matches!(spec_version, Some(x) if x == "json-ld-1.0") {
        return Ok(TestOutcome::Inapplicable(
            "specVersion is json-ld-1.0".into(),
        ));
    }
    let mut options = options.with_document_loader_closure(|| build_fs_loader(e.loader()));
    if options.base().is_none() {
        let base = Iri::new(Arc::from(e.action()?.iri().unwrap().unwrap().as_ref()))?;
        options = options.with_base(base);
    }
    let bytes = e.action_content()?.0;
    let jldp = sophia::jsonld::JsonLdParser::new_with_options(options);
    let got = jldp.parse(&bytes[..]).collect_quads::<LightDataset>();

    if !positive {
        if let Ok(value) = got {
            let c = value.quads().count();
            return Ok(TestOutcome::Failed(format!(
                "Expected error, instead successfully parsed {c} quads"
            )));
        } else {
            return Ok(TestOutcome::Passed);
        }
    }

    let got = got?;

    let exp_data = e.result_content()?.0;
    let exp = sophia::turtle::parser::gnq::parse_bufread(&exp_data[..]).collect_quads()?;

    match sophia::isomorphism::isomorphic_datasets(&got, &exp)? {
        true => Ok(TestOutcome::Passed),
        false => {
            let stringify = |ds| {
                sophia::turtle::serializer::nq::NQuadsSerializer::new_stringifier()
                    .serialize_dataset(&ds)
                    .unwrap()
                    .to_string()
            };
            eprintln!("#### {}\n", e.id().iri().unwrap());
            eprintln!("# GOT\n {}\n", stringify(got));
            eprintln!("# EXP\n {}\n", stringify(exp));
            Ok(TestOutcome::Failed(
                "Parsed dataset does not match expected result".into(),
            ))
        }
    }
}

/**********************************/

/// 'P' for jldt:PositiveEluationTest, 'N' for jldt:NegativeEvaluationTest
fn jldt_subtype(e: &MyEntry) -> Option<char> {
    let types = e
        .get_all_terms(rdf::type_)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    for t in types {
        if let Some(iri) = t.iri() {
            if iri.as_str()
                == "https://w3c.github.io/json-ld-api/tests/vocab#PositiveEvaluationTest"
            {
                return Some('P');
            } else if iri.as_str()
                == "https://w3c.github.io/json-ld-api/tests/vocab#NegativeEvaluationTest"
            {
                return Some('N');
            }
        }
    }
    None
}

fn build_fs_loader(hl: &Arc<HarnessLoader>) -> FsLoader {
    let mut fs_loader = FsLoader::default();
    for (iri, path) in hl.caches() {
        fs_loader.mount(iri.as_ref().map_unchecked(Arc::from), path.clone());
    }
    fs_loader
}
