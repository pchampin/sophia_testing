use crate::ns::earl;
use sophia::api::ns::NsTerm;

/// The outcome of a test.
///
/// See <https://www.w3.org/TR/EARL10-Schema/#OutcomeValue>
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum TestOutcome {
    /// This test was passed with success
    Passed,
    /// This test was failed (includes an explanation)
    Failed(String),
    /// It is unclear weather the test passed or failed (includes an explanation)
    CantTell(String),
    /// The test is not applicable (includes an explanation)
    Inapplicable(String),
    /// The test has not been carried out (includes an explanation)
    Untested(String),
}

impl TestOutcome {
    /// The [EARL](https://www.w3.org/TR/EARL10-Schema/#OutcomeValue) IRI identifying this outcome.
    pub fn iri(&self) -> NsTerm<'static> {
        match self {
            TestOutcome::Passed => earl::passed,
            TestOutcome::Failed(_) => earl::failed,
            TestOutcome::CantTell(_) => earl::cantTell,
            TestOutcome::Inapplicable(_) => earl::inapplicable,
            TestOutcome::Untested(_) => earl::untested,
        }
    }

    /// The message (if any) attached to this outcome
    pub fn message(&self) -> Option<&str> {
        match self {
            TestOutcome::Passed => None,
            TestOutcome::Failed(msg) => Some(msg),
            TestOutcome::CantTell(msg) => Some(msg),
            TestOutcome::Inapplicable(msg) => Some(msg),
            TestOutcome::Untested(msg) => Some(msg),
        }
    }
}
