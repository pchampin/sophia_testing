use std::{collections::BTreeSet, convert::Infallible};

use sophia::{
    api::{
        dataset::{CollectibleDataset, DTerm},
        graph::MutableGraph,
        prelude::{Dataset, MutableDataset},
        source::{StreamResult, StreamResultExt, TripleSource},
        term::Term,
    },
    inmem::{
        dataset::FastDataset,
        index::{TermIndex, TermIndexFullError},
    },
};

/// This type wraps a `FastDataset`,
/// but add the ability to contain *empty* named graphs.
///
/// This ability is required to correctly pass some tests of the SPARQL test suite.
#[derive(Clone, Debug, Default)]
pub struct TestDataset {
    quads: FastDataset,
    graph_names: BTreeSet<u32>,
}

impl TestDataset {
    pub fn new() -> Self {
        Self::default()
    }

    #[expect(dead_code)] // could become useful in the future, or if reused elsewhere
    pub fn extend_default<TS: TripleSource>(
        &mut self,
        triples: TS,
    ) -> StreamResult<usize, TS::Error, TermIndexFullError> {
        self.quads.insert_all(triples.to_quads())
    }

    pub fn extend_named<T: Term, TS: TripleSource>(
        &mut self,
        name: T,
        triples: TS,
    ) -> StreamResult<usize, TS::Error, TermIndexFullError> {
        if let Ok(gi) = self.quads.terms_mut().ensure_index(name.borrow_term()) {
            self.graph_names.insert(gi);
        }
        self.quads
            .graph_mut(Some(name))
            .insert_all(triples)
            .map_sink_err(|_| TermIndexFullError())
    }
}

impl Dataset for TestDataset {
    type Quad<'x>
        = <FastDataset as Dataset>::Quad<'x>
    where
        Self: 'x;

    type Error = Infallible;

    fn quads(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, Self::Quad<'_>>> + '_ {
        self.quads.quads()
    }

    fn quads_matching<'s, 't, S, P, O, G>(
        &'s self,
        sm: S,
        pm: P,
        om: O,
        gm: G,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, Self::Quad<'s>>> + 't
    where
        's: 't,
        S: sophia::api::term::matcher::TermMatcher + 't,
        P: sophia::api::term::matcher::TermMatcher + 't,
        O: sophia::api::term::matcher::TermMatcher + 't,
        G: sophia::api::term::matcher::GraphNameMatcher + 't,
    {
        self.quads.quads_matching(sm, pm, om, gm)
    }

    fn contains<TS, TP, TO, TG>(
        &self,
        s: TS,
        p: TP,
        o: TO,
        g: sophia::api::term::GraphName<TG>,
    ) -> sophia::api::dataset::DResult<Self, bool>
    where
        TS: Term,
        TP: Term,
        TO: Term,
        TG: Term,
    {
        self.quads.contains(s, p, o, g)
    }

    fn subjects(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.subjects()
    }

    fn subjects_matching<'s, M: sophia::api::term::matcher::TermMatcher + 's>(
        &'s self,
        matcher: M,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'s, Self>>> + 's {
        self.quads.subjects_matching(matcher)
    }

    fn predicates(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.predicates()
    }

    fn predicates_matching<'s, M: sophia::api::term::matcher::TermMatcher + 's>(
        &'s self,
        matcher: M,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'s, Self>>> + 's {
        self.quads.predicates_matching(matcher)
    }

    fn objects(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.objects()
    }

    fn objects_matching<'s, M: sophia::api::term::matcher::TermMatcher + 's>(
        &'s self,
        matcher: M,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'s, Self>>> + 's {
        self.quads.objects_matching(matcher)
    }

    fn graph_names(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.graph_names
            .iter()
            .map(|i| Ok(self.quads.terms().get_term(*i)))
    }

    fn graph_names_matching<'s, M: sophia::api::term::matcher::TermMatcher + 's>(
        &'s self,
        matcher: M,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'s, Self>>> + 's {
        self.graph_names().filter(move |res| {
            if let Ok(gn) = res {
                matcher.matches(gn)
            } else {
                true
            }
        })
    }

    fn iris(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.iris()
    }

    fn blank_nodes(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.blank_nodes()
    }

    fn literals(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.literals()
    }

    fn triple_terms<'s>(
        &'s self,
    ) -> Box<dyn Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'s, Self>>> + 's>
    where
        DTerm<'s, Self>: Clone,
    {
        self.quads.triple_terms()
    }

    fn variables(
        &self,
    ) -> impl Iterator<Item = sophia::api::dataset::DResult<Self, DTerm<'_, Self>>> + '_ {
        self.quads.variables()
    }

    fn graph<'s, T>(
        &'s self,
        graph_name: sophia::api::term::GraphName<T>,
    ) -> impl sophia::api::prelude::Graph<Error = Self::Error> + 's
    where
        T: Term + 's,
    {
        self.quads.graph(graph_name)
    }

    fn partial_union_graph<'s, M>(
        &'s self,
        selector: M,
    ) -> impl sophia::api::prelude::Graph<Error = Self::Error> + 's
    where
        M: sophia::api::term::matcher::GraphNameMatcher + 's,
    {
        self.quads.partial_union_graph(selector)
    }

    fn union_graph<'s>(&'s self) -> impl sophia::api::prelude::Graph<Error = Self::Error> + 's {
        self.quads.union_graph()
    }

    fn into_union_graph(self) -> impl sophia::api::prelude::Graph<Error = Self::Error>
    where
        Self: Sized,
    {
        self.quads.into_union_graph()
    }
}

impl CollectibleDataset for TestDataset {
    type CollectError = <FastDataset as CollectibleDataset>::CollectError;

    fn from_quad_source<TS: sophia::api::prelude::QuadSource>(
        quads: TS,
    ) -> StreamResult<Self, TS::Error, Self::CollectError> {
        let quads: FastDataset = quads.collect_quads()?;
        let graph_names = quads
            .graph_names()
            .map(Result::unwrap)
            .map(|gn| quads.terms().get_index(gn).unwrap())
            .collect();
        Ok(Self { quads, graph_names })
    }
}
