use std::{collections::HashMap, error::Error, io::Write, process::Stdio};

use sophia::{
    api::{
        source::{QuadSource, TripleSource},
        term::{IriRef, SimpleTerm, Term},
    },
    inmem::{dataset::LightDataset, graph::LightGraph},
    iri::Iri,
    turtle::parser::{nq, nt},
};
use sophia_testing::{Entry, TestOutcome, TestRunner};

use crate::{
    harness_loader::HarnessLoader,
    ns::{rdf_canon_test, rdf_test},
};

pub fn new(
    project: Iri<String>,
    assertor: Iri<String>,
    command: Vec<String>,
    overrides: HashMap<String, TestOutcome>,
) -> TestRunner<'static, LightGraph, HarnessLoader, Vec<String>> {
    TestRunner::new_with_extra(convert_iri(project), convert_iri(assertor), command)
        .with_overrides(overrides)
        .with_callback2(rdf_canon_test("RDFC10EvalTest"), parser_eval_identical)
        .with_callback2(rdf_canon_test("RDFC10MapTest"), inapplicable)
        .with_callback2(rdf_canon_test("RDFC10NegativeEvalTest"), inapplicable)
        .with_callback2(rdf_test("TestNQuadsNegativeSyntax"), parser_negative_syntax)
        .with_callback2(rdf_test("TestNQuadsPositiveC14N"), parser_eval_identical)
        .with_callback2(rdf_test("TestNQuadsPositiveSyntax"), parser_positive_syntax)
        .with_callback2(
            rdf_test("TestNTriplesNegativeSyntax"),
            parser_negative_syntax,
        )
        .with_callback2(rdf_test("TestNTriplesPositiveC14N"), parser_eval_identical)
        .with_callback2(
            rdf_test("TestNTriplesPositiveSyntax"),
            parser_positive_syntax,
        )
        .with_callback2(rdf_test("TestTrigEval"), quad_parser_eval)
        .with_callback2(
            rdf_test("TestTrigNegativeEval"),
            parser_negative_syntax, // this is not an error; there does not seem to be any difference
                                    // between TestTrigNegativeEval and TestTrigNegativeSyntax ;
                                    // I suspect that the latter may be a typo...
        )
        .with_callback2(rdf_test("TestTrigNegativeSyntax"), parser_negative_syntax)
        .with_callback2(rdf_test("TestTrigPositiveSyntax"), parser_positive_syntax)
        .with_callback2(rdf_test("TestTurtleEval"), triple_parser_eval)
        .with_callback2(
            rdf_test("TestTurtleNegativeEval"),
            parser_negative_syntax, // this is not an error; there does not seem to be any difference
                                    // between TestTurtleNegativeEval and TestTurtleNegativeSyntax ;
                                    // I suspect that the latter may be a typo...
        )
        .with_callback2(rdf_test("TestTurtleNegativeSyntax"), parser_negative_syntax)
        .with_callback2(rdf_test("TestTurtlePositiveSyntax"), parser_positive_syntax)
        .with_callback2(rdf_test("TestXMLEval"), triple_parser_eval)
        .with_callback2(rdf_test("TestXMLNegativeSyntax"), parser_negative_syntax)
}

#[expect(clippy::ptr_arg)] // because TestRunner::with_callback2 expects that signature
fn parser_eval_identical(
    e: &MyEntry,
    command: &Vec<String>,
) -> Result<TestOutcome, Box<dyn Error>> {
    let action = e.action_content()?.0;
    let exp = e.result_content()?.0;

    let got = match run_command(e, command, &action)? {
        Ok(stdout) => stdout,
        Err(outcome) => return Ok(outcome),
    };

    if got == exp {
        Ok(TestOutcome::Passed)
    } else {
        let got = String::from_utf8(got)?;
        let exp = String::from_utf8(exp)?;
        Ok(TestOutcome::Failed(format!(
            "Got {got:?} instead of {exp:?}"
        )))
    }
}

#[expect(clippy::ptr_arg)] // because TestRunner::with_callback2 expects that signature
fn parser_negative_syntax(
    e: &MyEntry,
    command: &Vec<String>,
) -> Result<TestOutcome, Box<dyn Error>> {
    let action = e.action_content()?.0;
    let mut child = std::process::Command::new(&command[0])
        .args(expand_magic_args(command, e)?)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    child.stdin.as_mut().unwrap().write_all(&action)?;
    let output = child.wait_with_output()?;
    if output.status.success() {
        Ok(TestOutcome::Failed("command did not fail".into()))
    } else {
        Ok(TestOutcome::Passed)
    }
}

#[expect(clippy::ptr_arg)] // because TestRunner::with_callback2 expects that signature
fn parser_positive_syntax(
    e: &MyEntry,
    command: &Vec<String>,
) -> Result<TestOutcome, Box<dyn Error>> {
    let action = e.action_content()?.0;
    let mut child = std::process::Command::new(&command[0])
        .args(expand_magic_args(command, e)?)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()?;
    child.stdin.as_mut().unwrap().write_all(&action)?;
    let output = child.wait_with_output()?;
    if output.status.success() {
        Ok(TestOutcome::Passed)
    } else {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        Ok(TestOutcome::Failed(err))
    }
}

#[expect(clippy::ptr_arg)] // because TestRunner::with_callback2 expects that signature
fn quad_parser_eval(e: &MyEntry, command: &Vec<String>) -> Result<TestOutcome, Box<dyn Error>> {
    let action = e.action_content()?.0;
    let exp: LightDataset = e.result_dataset()?;

    let got = match run_command(e, command, &action)? {
        Ok(stdout) => stdout,
        Err(outcome) => return Ok(outcome),
    };
    let got: LightDataset = nq::parse_bufread(&got[..]).collect_quads()?;

    if sophia::isomorphism::isomorphic_datasets(&got, &exp)? {
        Ok(TestOutcome::Passed)
    } else {
        Ok(TestOutcome::Failed(
            "Parsed graph does not match expected result".into(),
        ))
    }
}

#[expect(clippy::ptr_arg)] // because TestRunner::with_callback2 expects that signature
fn triple_parser_eval(e: &MyEntry, command: &Vec<String>) -> Result<TestOutcome, Box<dyn Error>> {
    let action = e.action_content()?.0;
    let exp: LightGraph = e.result_graph()?;

    let got = match run_command(e, command, &action)? {
        Ok(stdout) => stdout,
        Err(outcome) => return Ok(outcome),
    };
    let got: LightGraph = nt::parse_bufread(&got[..]).collect_triples()?;

    if sophia::isomorphism::isomorphic_graphs(&got, &exp)? {
        Ok(TestOutcome::Passed)
    } else {
        Ok(TestOutcome::Failed(
            "Parsed graph does not match expected result".into(),
        ))
    }
}

fn inapplicable(_e: &MyEntry, _command: &Vec<String>) -> Result<TestOutcome, Box<dyn Error>> {
    Ok(TestOutcome::Inapplicable(
        "Not supported (yet) by the command-line test-runner".into(),
    ))
}

/**********************************/

fn convert_iri(iri: Iri<String>) -> SimpleTerm<'static> {
    SimpleTerm::Iri(IriRef::new_unchecked(iri.unwrap().into()))
}

fn run_command(
    e: &MyEntry,
    command: &[String],
    input: &[u8],
) -> Result<Result<Vec<u8>, TestOutcome>, Box<dyn Error>> {
    let mut child = std::process::Command::new(&command[0])
        .args(expand_magic_args(command, e)?)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child.stdin.as_mut().unwrap().write_all(input)?;
    let output = child.wait_with_output()?;
    if output.status.success() {
        Ok(Ok(output.stdout))
    } else {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        Ok(Err(TestOutcome::CantTell(err)))
    }
}

fn expand_magic_args(args: &[String], e: &MyEntry) -> Result<Vec<String>, Box<dyn Error>> {
    args.iter()
        .skip(1)
        .map(|s| expand_magic_arg(s, e))
        .collect()
}

fn expand_magic_arg(arg: &str, e: &MyEntry) -> Result<String, Box<dyn Error>> {
    match arg {
        "%action_iri" => Ok(e.action()?.iri().unwrap().to_string()),
        "%hash_algorithm" => Ok(hash_algorithm(e)),
        _ => Ok(arg.to_string()),
    }
}

fn hash_algorithm(e: &MyEntry) -> String {
    let prop = Iri::new_unchecked("https://w3c.github.io/rdf-canon/tests/vocab#hashAlgorithm");
    e.get_all_terms(prop)
        .find_map(Result::ok)
        .and_then(|t| t.lexical_form().map(String::from))
        .unwrap_or("SHA256".into())
}

type MyEntry = Entry<LightGraph, HarnessLoader>;
