use super::{TestOutcome, TestResult};
use crate::ns::{dct, earl, foaf};
use chrono::prelude::*;
use sophia::{
    api::{
        MownStr,
        ns::rdf,
        source::{Source, StreamError::SinkError, StreamResult},
        term::{BnodeId, SimpleTerm, Term},
    },
    iri::IriRef,
};
use std::convert::Infallible;

/// A set of [`TestResult`]s.
pub struct TestReport {
    pub(super) subject: SimpleTerm<'static>,
    pub(super) assertor: SimpleTerm<'static>,
    pub(super) results: Vec<TestResult>,
}

impl TestReport {
    /// The subject (thing being tested) of this report
    pub fn subject(&self) -> &SimpleTerm<'static> {
        &self.subject
    }

    /// The assertor (entity performing the tests) of this report
    pub fn assertor(&self) -> &SimpleTerm<'static> {
        &self.assertor
    }

    /// Iterate over all the results of this report
    pub fn results(&self) -> &[TestResult] {
        self.results.as_ref()
    }

    /// Iterate over all the passed tests of this report
    pub fn passed(&self) -> impl Iterator<Item = &TestResult> {
        self.results
            .iter()
            .filter(|tr| matches!(tr.outcome, TestOutcome::Passed))
    }

    /// Iterate over all the failed tests of this report
    pub fn failed(&self) -> impl Iterator<Item = &TestResult> {
        self.results
            .iter()
            .filter(|tr| matches!(tr.outcome, TestOutcome::Failed(_)))
    }

    /// Iterate over all the undecided tests of this report
    pub fn cant_tell(&self) -> impl Iterator<Item = &TestResult> {
        self.results
            .iter()
            .filter(|tr| matches!(tr.outcome, TestOutcome::CantTell(_)))
    }

    /// Iterate over all the inapplicable tests of this report
    pub fn inapplicable(&self) -> impl Iterator<Item = &TestResult> {
        self.results
            .iter()
            .filter(|tr| matches!(tr.outcome, TestOutcome::Inapplicable(_)))
    }

    /// Iterate over all the untested tests of this report
    pub fn untested(&self) -> impl Iterator<Item = &TestResult> {
        self.results
            .iter()
            .filter(|tr| matches!(tr.outcome, TestOutcome::Untested(_)))
    }

    /// Produce an [EARL](https://www.w3.org/ns/earl) version of this report
    pub fn triples(&self) -> ReportTriples<'_> {
        ReportTriples {
            report: self,
            index: 0,
        }
    }

    /// Merge two reports into a single one
    ///
    /// # Panic
    /// if the two reports don't have the same subject and assertor
    pub fn merge(mut self, other: TestReport) -> TestReport {
        assert!(self.subject == other.subject);
        assert!(self.assertor == other.assertor);
        self.results.extend_from_slice(&other.results);
        self
    }
}

/// [`TripleSource`](sophia::api::source::TripleSource) returned by [`TestReport::triples`]
pub struct ReportTriples<'a> {
    report: &'a TestReport,
    index: usize,
}

impl<'a> Source for ReportTriples<'a> {
    type Item<'x> = [SimpleTerm<'static>; 3];

    type Error = Infallible;

    fn try_for_some_item<E, F>(&mut self, mut f: F) -> StreamResult<bool, Self::Error, E>
    where
        E: std::error::Error,
        F: FnMut(Self::Item<'_>) -> Result<(), E>,
    {
        let f = &mut f;
        if self.index >= self.report.results.len() {
            return Ok(false);
        }
        if self.index == 0 {
            let here = IriRef::new_unchecked("");
            triple(f, here, foaf::primaryTopic, &self.report.subject)?;
            triple(f, here, foaf::maker, &self.report.assertor)?;
            triple(f, here, dct::issued, dt2t(Utc::now()))?;
        }
        let result = &self.report.results[self.index];
        let bna = BnodeId::new_unchecked(format!("a{:04}", self.index));
        let bnr = BnodeId::new_unchecked(format!("r{:04}", self.index));
        triple(f, &bna, rdf::type_, earl::Assertion)?;
        triple(f, &bna, earl::assertedBy, &self.report.assertor)?;
        triple(f, &bna, earl::subject, &self.report.subject)?;
        triple(f, &bna, earl::mode, earl::automatic)?;
        if let Some(iri) = result.test() {
            triple(f, &bna, earl::test, iri)?;
        }
        triple(f, &bna, earl::result, &bnr)?;
        triple(f, &bnr, rdf::type_, earl::TestResult)?;
        triple(f, &bnr, dct::title, result.title())?;
        triple(f, &bnr, dct::date, dt2t(result.timestamp))?;
        triple(f, &bnr, earl::outcome, result.outcome.iri())?;
        if let Some(txt) = result.outcome().message() {
            triple(f, &bnr, earl::info, txt)?;
        }
        self.index += 1;
        Ok(true)
    }
}

fn triple<F, E, S, P, O>(f: &mut F, s: S, p: P, o: O) -> StreamResult<(), Infallible, E>
where
    F: FnMut([SimpleTerm<'static>; 3]) -> Result<(), E>,
    E: std::error::Error,
    S: Term,
    P: Term,
    O: Term,
{
    f([s.into_term(), p.into_term(), o.into_term()]).map_err(SinkError)
}

fn dt2t(datetime: DateTime<Utc>) -> SimpleTerm<'static> {
    let lex = datetime.to_rfc3339().into();
    let datatype = IriRef::new_unchecked(MownStr::from_ref(
        "http://www.w3.org/2001/XMLSchema#datetime",
    ));
    SimpleTerm::LiteralDatatype(lex, datatype)
}
