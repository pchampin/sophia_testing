use super::*;
use chrono::*;
use sophia::{api::MownStr, iri::Iri};

/// Result of a single test.
///
/// See <https://www.w3.org/TR/EARL10-Schema/#TestResult>
#[derive(Clone, Debug)]
pub struct TestResult {
    pub(super) test: Option<Iri<MownStr<'static>>>,
    pub(super) title: String,
    pub(super) timestamp: DateTime<Utc>,
    pub(super) outcome: TestOutcome,
}

impl TestResult {
    /// The IRI of the test this result is about
    pub fn test(&self) -> Option<Iri<&str>> {
        self.test.as_ref().map(|iri| iri.as_ref())
    }

    /// The user-readable title of this result
    pub fn title(&self) -> &str {
        self.title.as_ref()
    }

    /// The date and time when this result was issued
    pub fn timestamp(&self) -> DateTime<Utc> {
        self.timestamp
    }

    /// The outcome of the test
    pub fn outcome(&self) -> &TestOutcome {
        &self.outcome
    }
}
