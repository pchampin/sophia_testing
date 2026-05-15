use std::{error::Error, ops::Deref};

use ns::mf;
use sophia::{
    api::{ns::rdf, prelude::*, term::SimpleTerm},
    inmem::graph::LightGraph,
    reasoner::{
        ReasonableGraph,
        d_entailment::{Nothing, Recognized, Sparql},
        ruleset::{Rdf, Rdfs, RuleSet, Simple},
    },
    resource::{Loader, ResourceError, ResourceErrorKind},
};
use sophia_testing::{report::TestOutcome, *};

use crate::harness_loader::HarnessLoader;

use super::MyEntry;

pub fn negative_entailment(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    test_entailment(SemanticsEntry(e), false)
}

pub fn positive_entailment(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    test_entailment(SemanticsEntry(e), true)
}

/**********************************/

fn test_entailment(
    e: SemanticsEntry,
    expected: bool,
) -> Result<TestOutcome, Box<dyn std::error::Error>> {
    log::trace!(
        "{} Test {} {}",
        if expected { "Positive" } else { "Negative" },
        e.id().iri().unwrap(),
        e.name().unwrap_or("".into())
    );
    let d = e.recognized_datatypes()?;
    if d.is_empty() {
        dispatch_ruleset::<Nothing>(e, expected)
    } else {
        if d.iter().any(|t| rdf::XMLLiteral == t || rdf::JSON == t) {
            Ok(TestOutcome::Inapplicable(
                "datatype rdf::XMLLiteral and rdf::JSON are not supported".into(),
            ))
        } else {
            dispatch_ruleset::<Sparql>(e, expected)
        }
    }
}

fn dispatch_ruleset<D: Recognized>(
    e: SemanticsEntry,
    expected: bool,
) -> Result<TestOutcome, Box<dyn std::error::Error>> {
    match e.entailment_regime()? {
        EntailmentRegime::Simple => do_test_entailment::<D, Simple>(e, expected),
        EntailmentRegime::Rdf => do_test_entailment::<D, Rdf>(e, expected),
        EntailmentRegime::Rdfs => do_test_entailment::<D, Rdfs>(e, expected),
    }
}

fn do_test_entailment<D: Recognized, R: RuleSet>(
    e: SemanticsEntry,
    expected: bool,
) -> Result<TestOutcome, Box<dyn std::error::Error>> {
    let probe = e.result_opt()?;
    let action = e.action_graph::<LightGraph>()?;
    let action = action.triples().collect_triples::<ReasonableGraph<D, R>>();
    if let Some(probe) = probe {
        if let Ok(action) = action {
            match action.entails(probe) {
                Ok(got) if got == expected => Ok(TestOutcome::Passed),
                Ok(_) => Ok(TestOutcome::Failed(format!(
                    "result graph was{} found to be entailed",
                    if expected { " not" } else { "" }
                ))),
                Err(_) => {
                    if expected {
                        Ok(TestOutcome::Failed(
                            "result graph was found inconsistent".into(),
                        ))
                    } else {
                        // the test suite considers inconsistent result graphs as NegativeEntailmentTests
                        Ok(TestOutcome::Passed)
                    }
                }
            }
        } else {
            Ok(TestOutcome::Failed(
                "action graph was found inconsistent".into(),
            ))
        }
    } else {
        if action.is_err() == expected {
            Ok(TestOutcome::Passed)
        } else {
            Ok(TestOutcome::Failed(format!(
                "action graph was{} found inconsistent",
                if action.is_ok() { " not" } else { "" }
            )))
        }
    }
}

//
// SemanticsEntry
//

/// The resource used as the mf:action of a SPARQL test
#[derive(Clone, Debug)]
pub struct SemanticsEntry<'a, G = LightGraph, L = HarnessLoader>(&'a Entry<G, L>);

impl<'a, G, L> SemanticsEntry<'a, G, L>
where
    G: Graph + 'static,
    L: Loader,
{
    /// The entailment regime of this entry
    pub fn result_opt(&self) -> Result<Option<LightGraph>, ResourceError<G::Error>> {
        match self.get_term(mf::result)? {
            SimpleTerm::Iri(_) => self.result_graph().map(Some),
            SimpleTerm::LiteralDatatype(lex, dt) => match lex.as_ref() {
                "false" => Ok(None),
                _ => Err(ResourceErrorKind::UnexpectedValue {
                    id: self.id().into_term(),
                    predicate: mf::result.into_term(),
                    found_value: SimpleTerm::LiteralDatatype(lex, dt),
                }
                .into()),
            },
            term => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    /// The entailment regime of this entry
    fn entailment_regime(&self) -> Result<EntailmentRegime, ResourceError<G::Error>> {
        match self.get_term(mf::entailmentRegime)? {
            SimpleTerm::LiteralDatatype(lex, dt) => match lex.as_ref() {
                "simple" => Ok(EntailmentRegime::Simple),
                "RDF" => Ok(EntailmentRegime::Rdf),
                "RDFS" => Ok(EntailmentRegime::Rdfs),
                _ => Err(ResourceErrorKind::UnexpectedValue {
                    id: self.id().into_term(),
                    predicate: mf::entailmentRegime.into_term(),
                    found_value: SimpleTerm::LiteralDatatype(lex, dt),
                }
                .into()),
            },
            term => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    /// Whether this entry has a non-empty list of recognized datatypes.
    pub fn recognized_datatypes(
        &self,
    ) -> Result<Vec<SimpleTerm<'static>>, ResourceError<G::Error>> {
        self.get_term_items(mf::recognizedDatatypes).collect()
    }
}

impl<'a, G: Graph, L> Deref for SemanticsEntry<'a, G, L> {
    type Target = Entry<G, L>;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

#[derive(Clone, Copy, Debug)]
enum EntailmentRegime {
    Simple,
    Rdf,
    Rdfs,
}
