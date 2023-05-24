//
// Sparql Entry
//

use std::ops::Deref;

use sophia::{
    api::{
        MownStr,
        graph::{CollectibleGraph, Graph},
        ns::rdf,
        term::{SimpleTerm, Term},
    },
    inmem::graph::LightGraph,
    iri::{Iri, is_absolute_iri_ref},
    resource::{
        Loader, LoaderError, Resource, ResourceError, ResourceErrorKind, resource::ResourceResult,
    },
    sparql_client::ResultsDocument,
};
use sophia_testing::{
    Entry,
    ns::{mf, qt},
};

use crate::sophia_runner::test_dataset::TestDataset;

use super::sparql_result::MySparqlResult;

/// An entry of a manifest, representing one test.
#[derive(Clone, Debug)]
pub struct SparqlEntry<'a, G, L>(&'a Entry<G, L>);

impl<'a, G, L> SparqlEntry<'a, G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    /// Constructor
    pub fn new(entry: &'a Entry<G, L>) -> Self {
        SparqlEntry(entry)
    }

    /// The [`SparqlAction`] that is the action of this entry (if it is indeed one)
    pub fn sparql_action(&self) -> SparqlActionResult<G, L> {
        self.get_typed(mf::action)
    }

    #[expect(dead_code)] // could become useful in the future, or if reused elsewhere
    /// The query form of this entry, if any (for SPARQL manifests)
    pub fn query_form(&self) -> ResourceResult<Option<QueryForm>, G> {
        self.get_any_term(qt::queryForm).map(|opt| {
            opt.and_then(|term| {
                if term == qt::QueryAsk {
                    Some(QueryForm::Ask)
                } else if term == qt::QueryConstruct {
                    Some(QueryForm::Construct)
                } else if term == qt::QueryDescribe {
                    Some(QueryForm::Describe)
                } else if term == qt::QuerySelect {
                    Some(QueryForm::Select)
                } else {
                    None
                }
            })
        })
    }

    /// The SPARQL result as a [`MySparqlResult`]
    pub fn sparql_result(&self) -> ResourceResult<MySparqlResult, G> {
        match self.result()? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    match iri.as_str().rsplit(".").next().unwrap() {
                        "srx" => {
                            let (bytes, _) = self.loader().get(iri.clone())?;
                            let doc = ResultsDocument::from_xml(&bytes[..])
                                .map_err(|err| LoaderError::ParseError(iri, Box::new(err)))?;
                            Ok(MySparqlResult::from_results_doc(doc))
                        }
                        "srj" => {
                            let (bytes, _) = self.loader().get(iri.clone())?;
                            let doc = ResultsDocument::from_json(&bytes[..])
                                .map_err(|err| LoaderError::ParseError(iri, Box::new(err)))?;
                            Ok(MySparqlResult::from_results_doc(doc))
                        }
                        "ttl" => self
                            .loader()
                            .get_graph(iri)
                            .map(MySparqlResult::from_light_graph)
                            .map_err(ResourceError::from),
                        "rdf" => self
                            .loader()
                            .get_graph(iri)
                            .map(MySparqlResult::from_light_graph)
                            .map_err(ResourceError::from),
                        _ => Err(ResourceErrorKind::UnexpectedValue {
                            id: self.id().clone(),
                            predicate: mf::result.into_term(),
                            found_value: self.result()?,
                        }
                        .into()),
                    }
                } else {
                    Err(
                        ResourceErrorKind::IriNotAbsolute(iri_ref.map_unchecked(MownStr::into))
                            .into(),
                    )
                }
            }
            term => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }
}

impl<'a, G: Graph, L> Deref for SparqlEntry<'a, G, L> {
    type Target = Entry<G, L>;

    fn deref(&self) -> &Self::Target {
        self.0
    }
}

/// An enum of query forms
pub enum QueryForm {
    /// A SPARQL ASK query
    Ask,
    /// A SPARQL CONSTRUCT query
    Construct,
    /// A SPARQL DESCRIBE query
    Describe,
    /// A SPARQL SELECT query
    Select,
}

//
// SparqlAction
//

/// The resource used as the mf:action of a SPARQL test
#[derive(Clone, Debug)]
pub struct SparqlAction<G, L>(Resource<G, L>);

impl<G, L> SparqlAction<G, L>
where
    G: Graph + 'static,
    L: Loader,
{
    /// Constructor
    pub fn new(rsc: Resource<G, L>) -> SparqlActionResult<G, L> {
        rsc.get_term(qt::query)?;
        Ok(Self(rsc))
    }

    /// The content of the query/input of this entry.
    ///
    /// This expects that the value of qt:query is an IRI.
    pub fn query_iri(&self) -> Result<Iri<MownStr<'_>>, ResourceError<G::Error>> {
        match self.get_term(qt::query)? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    Ok(Iri::new_unchecked(iri_ref.unwrap()))
                } else {
                    Err(
                        ResourceErrorKind::IriNotAbsolute(iri_ref.map_unchecked(MownStr::into))
                            .into(),
                    )
                }
            }
            term => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    /// The content of the query/input of this entry.
    ///
    /// This expects that the value of qt:query is an IRI.
    pub fn query_content(&self) -> ResourceResult<(Vec<u8>, String), G> {
        match self.get_term(qt::query)? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    self.loader().get(iri).map_err(ResourceError::from)
                } else {
                    Err(
                        ResourceErrorKind::IriNotAbsolute(iri_ref.map_unchecked(MownStr::into))
                            .into(),
                    )
                }
            }
            term => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    /// The dataset for this SPARQL action, as a TestDataset.
    ///
    /// This expects that the values of qt:data and qt:graphData, if present, is an IRIs.
    pub fn dataset(&self) -> ResourceResult<TestDataset, G> {
        let mut ret: TestDataset = match self.get_any_term(qt::data)? {
            Some(SimpleTerm::Iri(iri_ref)) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    self.loader()
                        .get_dataset(iri)
                        .map_err(ResourceError::from)?
                } else {
                    return Err(ResourceErrorKind::IriNotAbsolute(
                        iri_ref.map_unchecked(MownStr::into),
                    )
                    .into());
                }
            }
            Some(term) => {
                return Err(ResourceErrorKind::UnexpectedKind {
                    id: self.id().into_term(),
                    predicate: rdf::type_.into_term(),
                    found_kind: term.kind(),
                }
                .into());
            }
            None => TestDataset::new(),
        };
        for res in self.named_graph_name() {
            let iri = res?;
            let graph: LightGraph = self.loader().get_graph(iri.clone())?;
            ret.extend_named(iri, graph.triples())
                .expect("TestDataset's index is full");
        }
        Ok(ret)
    }

    /// The named graphs for this SPARQL action, as a graph.
    ///
    /// This expects that the value of qt:graphData, if present, is an IRI.
    ///
    /// Not all SPARQL action have a qt:graphData.
    ///
    /// Special case: the tests in <https://w3c.github.io/rdf-tests/sparql/sparql10/dataset/>
    /// do not have ant qt:data or qt:graphData,
    /// but instead use FROM and FROM NAMED clauses in the SPARQL query.
    /// Because our SPARQL processor does not dynamically load named graphs with FROM and FROM NAMED,
    /// we prepare a dataset with all possible graph names.
    pub fn named_graph_name(
        &self,
    ) -> Box<dyn Iterator<Item = ResourceResult<Iri<MownStr<'static>>, G>> + '_> {
        if self
            .get_any_term(qt::graphData)
            .map(|opt| opt.is_some())
            .unwrap_or(false)
        {
            // yield values of qt:graphData
            Box::new(self.get_all_terms(qt::graphData).map(|res| {
                match res {
                    Ok(SimpleTerm::Iri(iri_ref)) => {
                        if is_absolute_iri_ref(&iri_ref) {
                            Ok(Iri::new_unchecked(iri_ref.unwrap()))
                        } else {
                            Err(ResourceErrorKind::IriNotAbsolute(
                                iri_ref.map_unchecked(MownStr::into),
                            )
                            .into())
                        }
                    }
                    Ok(term) => Err(ResourceErrorKind::UnexpectedKind {
                        id: self.id().into_term(),
                        predicate: rdf::type_.into_term(),
                        found_kind: term.kind(),
                    }
                    .into()),
                    Err(err) => Err(err),
                }
            }))
        } else if let base = self.query_iri().unwrap()
            && base.contains("/dataset/dataset-")
        {
            // special case:
            // generate values for tests in https://w3c.github.io/rdf-tests/sparql/sparql10/dataset/
            let base = base.clone().to_base();
            Box::new((1..=4).flat_map(move |i| {
                ["", "-dup"].map(|j| {
                    Ok(Iri::new_unchecked(
                        base.resolve_unchecked(&format!("data-g{i}{j}.ttl"))
                            .into_inner()
                            .into(),
                    ))
                })
            }))
        } else {
            Box::new(std::iter::empty())
        }
    }
}

impl<G: Graph, L> Deref for SparqlAction<G, L> {
    type Target = Resource<G, L>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<G, L> TryFrom<Resource<G, L>> for SparqlAction<G, L>
where
    G: Graph + 'static,
    L: Loader + 'static,
{
    type Error = ResourceError<G::Error>;

    fn try_from(value: Resource<G, L>) -> Result<Self, Self::Error> {
        SparqlAction::new(value)
    }
}

/// Type alias for fallible functions returning a [`SparqlAction`]
pub type SparqlActionResult<G, L> = ResourceResult<SparqlAction<G, L>, G>;
