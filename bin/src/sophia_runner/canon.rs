use std::{collections::HashMap, error::Error};

use sophia::{
    api::{parser::QuadParser, source::QuadSource, term::Term},
    c14n::{C14nError, rdfc10},
    inmem::dataset::LightDataset,
    iri::Iri,
    turtle::parser::nq::{self},
};
use sophia_testing::TestOutcome;

use crate::sophia_runner::MyEntry;

pub fn canon_eval(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let mut bytes = e.action_content()?.0;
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
    bytes.truncate(0);
    if let Err(err) = normalize(&hash_algorithm(e), &input, &mut bytes) {
        return Ok(TestOutcome::Untested(err));
    }
    let exp = e.result_content()?.0;

    if bytes == exp {
        Ok(TestOutcome::Passed)
    } else {
        let got = unsafe { String::from_utf8_unchecked(bytes) };
        Ok(TestOutcome::Failed(got))
    }
}

pub fn canon_map(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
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
    let map = match relabel(&hash_algorithm(e), &input) {
        Err(err) => return Ok(TestOutcome::Untested(err)),
        Ok((_, map)) => map,
    };
    let exp: HashMap<String, String> =
        serde_json::from_str(&String::from_utf8(e.result_content()?.0)?)?;
    for (key, val) in &exp {
        match map.get(key.as_str()) {
            None => return Ok(TestOutcome::Failed(format!("{key} was not mapped"))),
            Some(val2) if val.as_str() != val2 => {
                return Ok(TestOutcome::Failed(format!(
                    "{key} was mapped to {} (expected {val})",
                    val2.as_str()
                )));
            }
            _ => continue,
        }
    }
    Ok(TestOutcome::Passed)
}

pub fn canon_negative_eval(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    let mut bytes = e.action_content()?.0;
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
    bytes.truncate(0);
    match rdfc10::normalize(&input, &mut bytes) {
        Err(C14nError::ToxicGraph(_)) => Ok(TestOutcome::Passed),
        Err(err) => Ok(TestOutcome::Untested(format!(
            "could not canonicalize: {}",
            err
        ))),
        Ok(_) => Ok(TestOutcome::Failed("did not abort".into())),
    }
}

/**********************************/

fn hash_algorithm(e: &MyEntry) -> String {
    let prop = Iri::new_unchecked("https://w3c.github.io/rdf-canon/tests/vocab#hashAlgorithm");
    e.get_all_terms(prop)
        .find_map(Result::ok)
        .and_then(|t| t.lexical_form().map(String::from))
        .unwrap_or("SHA256".into())
}

fn normalize(hash_algorithm: &str, d: &LightDataset, bytes: &mut Vec<u8>) -> Result<(), String> {
    match hash_algorithm {
        "SHA256" => {
            rdfc10::normalize(d, bytes).map_err(|err| format!("could not canonicalize: {err}"))
        }
        "SHA384" => rdfc10::normalize_sha384(d, bytes)
            .map_err(|err| format!("could not canonicalize: {err}")),
        _ => Err(format!("hash function {hash_algorithm} is not implemented")),
    }
}

fn relabel<'a>(
    hash_algorithm: &str,
    d: &'a LightDataset,
) -> Result<(rdfc10::C14nQuads<'a, LightDataset>, rdfc10::C14nIdMap), String> {
    match hash_algorithm {
        "SHA256" => rdfc10::relabel(d).map_err(|err| format!("could not canonicalize: {err}")),
        "SHA384" => {
            rdfc10::relabel_sha384(d).map_err(|err| format!("could not canonicalize: {err}"))
        }
        _ => Err(format!("hash function {hash_algorithm} is not implemented")),
    }
}
