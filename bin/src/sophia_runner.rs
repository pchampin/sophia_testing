use std::collections::HashMap;

use sophia::{
    api::term::{IriRef, SimpleTerm},
    inmem::graph::LightGraph,
    iri::Iri,
};
use sophia_testing::{Entry, TestOutcome, TestRunner};

use crate::{
    harness_loader::HarnessLoader,
    ns::{jsonld_test, rdf_canon_test, rdf_test, semantics_test, sparql_test},
};

mod canon;
use canon::*;
mod jsonld;
use jsonld::*;
mod semantics;
use semantics::*;
mod sparql;
use sparql::*;
mod test_dataset;
mod turtle;
use turtle::*;
mod xml;
use xml::*;

pub fn new(
    project: Iri<String>,
    assertor: Iri<String>,
    overrides: HashMap<String, TestOutcome>,
) -> TestRunner<'static, LightGraph, HarnessLoader> {
    TestRunner::new(convert_iri(project), convert_iri(assertor))
        .with_overrides(overrides)
        .with_callback(jsonld_test("FromRDFTest"), jsonld_from_rdf)
        .with_callback(jsonld_test("ToRDFTest"), jsonld_to_rdf)
        .with_callback(rdf_canon_test("RDFC10EvalTest"), canon_eval)
        .with_callback(rdf_canon_test("RDFC10MapTest"), canon_map)
        .with_callback(
            rdf_canon_test("RDFC10NegativeEvalTest"),
            canon_negative_eval,
        )
        .with_callback(rdf_test("TestNQuadsNegativeSyntax"), nquads_negative_syntax)
        .with_callback(rdf_test("TestNQuadsPositiveC14N"), nquads_positive_c14n)
        .with_callback(rdf_test("TestNQuadsPositiveSyntax"), nquads_positive_syntax)
        .with_callback(
            rdf_test("TestNTriplesNegativeSyntax"),
            ntriples_negative_syntax,
        )
        .with_callback(rdf_test("TestNTriplesPositiveC14N"), ntriples_positive_c14n)
        .with_callback(
            rdf_test("TestNTriplesPositiveSyntax"),
            ntriples_positive_syntax,
        )
        .with_callback(rdf_test("TestTrigEval"), trig_eval)
        .with_callback(
            rdf_test("TestTrigNegativeEval"),
            trig_negative_syntax, // this is not an error; there does not seem to be any difference
                                  // between TestTrigNegativeEval and TestTrigNegativeSyntax ;
                                  // I suspect that the latter may be a typo...
        )
        .with_callback(rdf_test("TestTrigNegativeSyntax"), trig_negative_syntax)
        .with_callback(rdf_test("TestTrigPositiveSyntax"), trig_positive_syntax)
        .with_callback(rdf_test("TestTurtleEval"), turtle_eval)
        .with_callback(
            rdf_test("TestTurtleNegativeEval"),
            turtle_negative_syntax, // this is not an error; there does not seem to be any difference
                                    // between TestTurtleNegativeEval and TestTurtleNegativeSyntax ;
                                    // I suspect that the latter may be a typo...
        )
        .with_callback(rdf_test("TestTurtleNegativeSyntax"), turtle_negative_syntax)
        .with_callback(rdf_test("TestTurtlePositiveSyntax"), turtle_positive_syntax)
        .with_callback(rdf_test("TestXMLEval"), xml_eval)
        .with_callback(rdf_test("TestXMLNegativeSyntax"), xml_negative_syntax)
        .with_callback(
            semantics_test("NegativeEntailmentTest"),
            negative_entailment,
        )
        .with_callback(
            semantics_test("PositiveEntailmentTest"),
            positive_entailment,
        )
        .with_callback(
            sparql_test("NegativeSyntaxTest"),
            sparql_query_negative_syntax,
        )
        .with_callback(
            sparql_test("NegativeUpdateSyntaxTest"),
            sparql_update_negative_syntax,
        )
        .with_callback(
            sparql_test("NegativeSyntaxTest11"),
            sparql_query_negative_syntax,
        )
        .with_callback(
            sparql_test("PositiveSyntaxTest"),
            sparql_query_positive_syntax,
        )
        .with_callback(
            sparql_test("PositiveSyntaxTest11"),
            sparql_query_positive_syntax,
        )
        .with_callback(
            sparql_test("PositiveUpdateSyntaxTest"),
            sparq_update_positive_syntax,
        )
        .with_callback(sparql_test("QueryEvaluationTest"), sparql_query_eval)
        .with_callback(sparql_test("UpdateEvaluationTest"), sparql_update_eval)
}

/**********************************/

type MyEntry = Entry<LightGraph, HarnessLoader>;

fn convert_iri(iri: Iri<String>) -> SimpleTerm<'static> {
    SimpleTerm::Iri(IriRef::new_unchecked(iri.unwrap().into()))
}
