use super::*;

use chrono::prelude::*;
use sophia::api::MownStr;
use sophia::api::graph::CollectibleGraph;
use sophia::api::prelude::Graph;
use sophia::api::term::{SimpleTerm, Term};
use sophia::iri::{Iri, is_absolute_iri_ref};
use sophia::resource::Loader;
use sophia::resource::resource::ResourceResult;
use sophia::turtle::serializer::nt::write_term;
use std::borrow::Borrow;
use std::collections::HashMap;
use std::error::Error;

use crate::Manifest;
use crate::entry::Entry;

/// A [`TestRunner`] collects and runs all entries of a manifest,
/// and produces a [`TestReport`].
pub struct TestRunner<'a, G: Graph, L, X = ()> {
    subject: SimpleTerm<'static>,
    assertor: SimpleTerm<'static>,
    callbacks: Vec<(Iri<String>, TestCallback<'a, G, L, X>)>,
    overrides: HashMap<String, TestOutcome>,
    extra: X,
}

type TestCallback<'a, G, L, X> =
    Box<dyn FnMut(&Entry<G, L>, &X) -> Result<TestOutcome, Box<dyn Error>> + 'a>;

impl<'a, G, L> TestRunner<'a, G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    /// Create a new [`TestRunner`].
    ///
    /// In order to make it useful,
    /// it should be adeed test callbacks with
    /// [`TestRunner::with_callback`].
    pub fn new<S: Term, A: Term>(subject: S, assertor: A) -> Self {
        Self::new_with_extra(subject, assertor, ())
    }
}

impl<'a, G, L, X> TestRunner<'a, G, L, X>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    /// Create a new [`TestRunner`].
    ///
    /// In order to make it useful,
    /// it should be adeed test callbacks with
    /// [`TestRunner::with_callback`].
    pub fn new_with_extra<S: Term, A: Term>(subject: S, assertor: A, extra: X) -> Self {
        let subject = subject.into_term();
        let assertor = assertor.into_term();
        Self {
            subject,
            assertor,
            callbacks: vec![],
            overrides: HashMap::new(),
            extra,
        }
    }

    /// Add a new test callback and return the new [`TestRunner`].
    ///
    /// The new runner will run `callback` with all entries having type `test_type`.
    ///
    /// See also [TestRunner::with_callback2]
    #[must_use]
    pub fn with_callback<T, F>(mut self, test_type: Iri<T>, mut callback: F) -> Self
    where
        T: Borrow<str>,
        F: FnMut(&Entry<G, L>) -> Result<TestOutcome, Box<dyn Error>> + 'a,
    {
        self.callbacks.push((
            test_type.map_unchecked(|t| t.borrow().to_string()),
            Box::new(move |e, _| callback(e)),
        ));
        self
    }

    /// Add a new test callback and return the new [`TestRunner`].
    ///
    /// The new runner will run `callback` with all entries having type `test_type`.
    ///
    /// See also [TestRunner::with_callback]
    #[must_use]
    pub fn with_callback2<T, F>(mut self, test_type: Iri<T>, callback: F) -> Self
    where
        T: Borrow<str>,
        F: FnMut(&Entry<G, L>, &X) -> Result<TestOutcome, Box<dyn Error>> + 'a,
    {
        self.callbacks.push((
            test_type.map_unchecked(|t| t.borrow().to_string()),
            Box::new(callback),
        ));
        self
    }

    /// Add a list of overridden test outcomes.
    ///
    /// The new runner will not run the test for any test whose IRI is in the hashmap,
    /// and will instead report the corresponding test outcome.
    pub fn with_overrides(mut self, mut overrides: HashMap<String, TestOutcome>) -> Self {
        self.overrides.extend(overrides.drain());
        self
    }

    /// Run [all entries](Manifest::all_entries) in `manifest`
    /// and produce a [`TestReport`].
    ///
    /// See also [`TestRunner::run_filtered`], [`TestRunner::run_entries`], [`TestRunner::run_entry`]
    #[must_use]
    pub fn run(&mut self, manifest: Manifest<G, L>) -> TestReport {
        let results = manifest
            .all_entries()
            .map(|res| self.run_entry_result(res))
            .collect();
        TestReport {
            subject: self.subject.clone(),
            assertor: self.assertor.clone(),
            results,
        }
    }

    /// Run only [entries](Manifest::all_entries) in `manifest`
    /// that satisfy the provided predicate,
    /// and produce a [`TestReport`].
    ///
    /// NB: contrarily to [`TestRunner::run`],
    /// this method does not produce EARL report for erroneous entries
    /// (they are silently skipped, as if they didn't match `p`).
    ///
    /// See also [`TestRunner::run`], [`TestRunner::run_entries`], [`TestRunner::run_entry`]
    #[must_use]
    pub fn run_filtered<P>(&mut self, manifest: Manifest<G, L>, p: P) -> TestReport
    where
        P: FnMut(&Entry<G, L>) -> bool,
    {
        let filtered_entries = manifest.all_entries().filter_map(|res| res.ok()).filter(p);
        self.run_entries(filtered_entries)
    }

    /// Run only all `entries` and produce a [`TestReport`].
    ///
    /// NB: contrarily to [`TestRunner::run`],
    /// this method does not produce EARL report for erroneous entries
    /// (they are silently skipped, as if their name didn't match regex).
    ///
    /// See also [`TestRunner::run`], [`TestRunner::run_filtered`], [`TestRunner::run_entry`]
    #[must_use]
    pub fn run_entries(&mut self, entries: impl IntoIterator<Item = Entry<G, L>>) -> TestReport {
        let results = entries
            .into_iter()
            .map(|entry| self.run_entry(entry))
            .collect();
        TestReport {
            subject: self.subject.clone(),
            assertor: self.assertor.clone(),
            results,
        }
    }

    /// Run a single entry and returns a [`TestResult`].
    ///
    /// See also [`TestRunner::run`], [`TestRunner::run_filtered`], [`TestRunner::run_entries`]
    pub fn run_entry(&mut self, entry: Entry<G, L>) -> TestResult {
        let test = term2iri(entry.id());
        let title = entry.name().unwrap_or_else(|_| term2nt(entry.id()));
        if let Some(test_iri) = &test
            && let Some(outcome) = self.overrides.get(test_iri.as_str())
        {
            return TestResult {
                test,
                title,
                timestamp: Utc::now(),
                outcome: outcome.clone(),
            };
        }
        for etyp in entry.entry_types().filter_map(Result::ok) {
            for (ftyp, func) in &mut self.callbacks {
                if Term::eq(&etyp, &*ftyp) {
                    return match func(&entry, &self.extra) {
                        Ok(outcome) => TestResult {
                            test,
                            title,
                            timestamp: Utc::now(),
                            outcome,
                        },
                        Err(err) => TestResult {
                            test,
                            title,
                            timestamp: Utc::now(),
                            outcome: TestOutcome::Untested(format!(
                                "Error while running test: {}",
                                err
                            )),
                        },
                    };
                }
            }
        }
        TestResult {
            test,
            title,
            timestamp: Utc::now(),
            outcome: TestOutcome::Untested("No recognizable type".into()),
        }
    }

    fn run_entry_result(&mut self, entry_res: ResourceResult<Entry<G, L>, G>) -> TestResult {
        match entry_res {
            Err(err) => {
                let res_id = err.resource_id();
                let test = term2iri(&res_id);
                let title = term2nt(&res_id);
                TestResult {
                    test,
                    title,
                    timestamp: Utc::now(),
                    outcome: TestOutcome::Untested(format!("Can not load entry: {}", err)),
                }
            }
            Ok(entry) => self.run_entry(entry),
        }
    }
}

fn term2iri<T: Term>(t: T) -> Option<Iri<MownStr<'static>>> {
    t.iri()
        .filter(|iri| is_absolute_iri_ref(iri))
        .map(|iri| Iri::new_unchecked(iri.to_string().into()))
}

fn term2nt<T: Term>(t: T) -> String {
    let mut bytes = vec![];
    write_term::<_, _, false>(&mut bytes, t).unwrap();
    unsafe { String::from_utf8_unchecked(bytes) }
}
