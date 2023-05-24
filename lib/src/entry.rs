//! This create defies the [`Entry`] type and other related types.

use crate::ns::mf;
use sophia::{
    api::{MownStr, dataset::CollectibleDataset, graph::CollectibleGraph, term::SimpleTerm},
    iri::is_absolute_iri_ref,
    resource::{Loader, Resource, ResourceErrorKind},
};
use sophia::{
    api::{ns::rdf, prelude::*},
    resource::{ResourceError, resource::ResourceResult},
};
use std::ops::Deref;

/// An entry of a manifest, representing one test.
#[derive(Clone, Debug)]
pub struct Entry<G, L>(Resource<G, L>);

impl<G, L> Entry<G, L>
where
    G: Graph + 'static,
    L: Loader,
{
    /// Constructor
    pub fn new(rsc: Resource<G, L>) -> EntryResult<G, L> {
        if rsc.get_any_term(rdf::type_)?.is_none() {
            return Err(ResourceErrorKind::NoValueFor {
                id: rsc.id().into_term(),
                predicate: rdf::type_.into_term(),
            }
            .into());
        }
        rsc.get_term(mf::action)?;
        Ok(Entry(rsc))
    }

    /// The type of this entry
    ///
    /// NB: this assumes that the entry will have exactly one type.
    /// In doubt, use [`Entry::entry_types`] instead.
    pub fn entry_type(&self) -> ResourceResult<IriRef<MownStr<'static>>, G> {
        match self.get_term(rdf::type_)? {
            SimpleTerm::Iri(iri) => Ok(iri),
            term => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    /// The types of this entry
    ///
    /// NB: if it is known that the entry has exactly one type,
    /// then [`Entry::entry_type`] is more appropriate.
    pub fn entry_types(
        &self,
    ) -> impl Iterator<Item = ResourceResult<IriRef<MownStr<'static>>, G>> + '_ {
        self.get_all_terms(rdf::type_).map(|res| match res {
            Ok(SimpleTerm::Iri(iri)) => Ok(iri),
            Ok(term) => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
            Err(err) => Err(err),
        })
    }

    /// The name of this entry
    pub fn name(&self) -> ResourceResult<String, G> {
        let t = self.get_term(mf::name)?;
        match t.lexical_form() {
            Some(lex) => Ok(lex.into()),
            None => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: mf::name.into_term(),
                found_kind: t.kind(),
            }
            .into()),
        }
    }

    /// The action/input of this entry, as a term.
    ///
    /// See also [`Entry::action_content`], [`Entry::action_graph`].
    pub fn action(&self) -> ResourceResult<SimpleTerm<'static>, G> {
        self.get_term(mf::action)
    }

    /// The content of the action/input of this entry.
    ///
    /// This expects that the value of mf:action is an absolute IRI.
    ///
    /// See also [`Entry::action_graph`].
    pub fn action_content(&self) -> ResourceResult<(Vec<u8>, String), G> {
        match self.action()? {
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

    /// The action/input of this entry, as a dataset.
    ///
    /// This expects that the value of mf:action is an IRI.
    ///
    /// Not all entries have an action that can be parsed as a dataset;
    /// see also [`Entry::action`].
    pub fn action_dataset<H>(&self) -> ResourceResult<H, G>
    where
        H: CollectibleDataset,
    {
        match self.action()? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    self.loader().get_dataset(iri).map_err(ResourceError::from)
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

    /// The action/input of this entry, as a graph.
    ///
    /// This expects that the value of mf:action is an IRI.
    ///
    /// Not all entries have an action that can be parsed as a graph;
    /// see also [`Entry::action`].
    pub fn action_graph<H>(&self) -> ResourceResult<H, G>
    where
        H: CollectibleGraph,
    {
        match self.action()? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    self.loader().get_graph(iri).map_err(ResourceError::from)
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

    /// The features of this entry
    pub fn features(&self) -> ResourceResult<Vec<SimpleTerm<'static>>, G> {
        self.get_all_terms(mf::feature).collect()
    }

    /// The result/expected output of this entry, as a term.
    ///
    /// See also [`Entry::result_content`], [`Entry::result_graph`].
    pub fn result(&self) -> ResourceResult<SimpleTerm<'static>, G> {
        self.get_term(mf::result)
    }

    /// The content of the result/expected output of this entry.
    ///
    /// This expects that the value of mf:result is an absolute IRI.
    ///
    /// See also [`Entry::result_graph`].
    pub fn result_content(&self) -> ResourceResult<(Vec<u8>, String), G> {
        match self.result()? {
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

    /// The result/expected output of this entry, as a graph.
    ///
    /// This expects that the value of mf:result is an absolute IRI.
    ///
    /// Not all entries have an result that can be parsed as a graph;
    /// see also [`Entry::result`].
    pub fn result_graph<H>(&self) -> ResourceResult<H, G>
    where
        H: CollectibleGraph,
    {
        match self.result()? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    self.loader().get_graph(iri).map_err(ResourceError::from)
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

    /// The result/expected output of this entry, as a dataset.
    ///
    /// This expects that the value of mf:result is an absolute IRI.
    ///
    /// Not all entries have an result that can be parsed as a dataset;
    /// see also [`Entry::result`].
    pub fn result_dataset<H>(&self) -> ResourceResult<H, G>
    where
        H: CollectibleDataset,
    {
        match self.result()? {
            SimpleTerm::Iri(iri_ref) => {
                if is_absolute_iri_ref(&iri_ref) {
                    let iri = Iri::new_unchecked(iri_ref.unwrap());
                    self.loader().get_dataset(iri).map_err(ResourceError::from)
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

impl<G: Graph, L> Deref for Entry<G, L> {
    type Target = Resource<G, L>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<G, L> TryFrom<Resource<G, L>> for Entry<G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    type Error = ResourceError<G::Error>;

    fn try_from(value: Resource<G, L>) -> Result<Self, Self::Error> {
        Entry::new(value)
    }
}

/// Type alias for fallible functions returning an [`Entry`]
pub type EntryResult<G, L> = ResourceResult<crate::entry::Entry<G, L>, G>;

#[cfg(test)]
mod test {
    use sophia::resource::LocalLoader;

    use super::*;
    use crate::test::*;

    #[test]
    fn action() -> TestResult {
        let e = entries()?;
        assert!(Term::eq(&e[0].action()?, E1));
        assert!(Term::eq(&e[1].action()?, "foo"));
        Ok(())
    }

    #[test]
    fn action_content() -> TestResult {
        let e = entries()?;
        let got = e[0].action_content()?.0;
        let exp = std::fs::read_to_string("test/example1.ttl")?.into_bytes();
        assert_eq!(got, exp);
        Ok(())
    }

    #[test]
    fn action_graph() -> TestResult {
        let e = entries()?;
        let got: MyGraph = e[0].action_graph()?;
        let exp: MyGraph = {
            let data = std::fs::read_to_string("test/example1.ttl")?;
            let base = Some(E1.map_unchecked(Box::from).to_iri_ref().to_base());
            let parser = sophia::turtle::parser::turtle::TurtleParser::new().with_base(base);
            parser.parse(data.as_bytes()).collect_triples()?
        };
        assert!(sophia::isomorphism::isomorphic_graphs(&got, &exp)?);
        Ok(())
    }

    #[test]
    fn result() -> TestResult {
        let e = entries()?;
        assert!(Term::eq(&e[0].result()?, E3));
        assert!(Term::eq(&e[1].result()?, "bar"));
        Ok(())
    }

    #[test]
    fn result_content() -> TestResult {
        let e = entries()?;
        let got = e[0].result_content()?.0;
        let exp = std::fs::read_to_string("test/example3.ttl")?.into_bytes();
        assert_eq!(got, exp);
        Ok(())
    }

    #[test]
    fn result_graph() -> TestResult {
        let e = entries()?;
        let got: MyGraph = e[0].result_graph()?;
        let exp: MyGraph = {
            let data = std::fs::read_to_string("test/example3.ttl")?;
            let base = Some(E3.map_unchecked(Box::from).to_iri_ref().to_base());
            let parser = sophia::turtle::parser::turtle::TurtleParser::new().with_base(base);
            parser.parse(data.as_bytes()).collect_triples()?
        };
        assert!(sophia::isomorphism::isomorphic_graphs(&got, &exp)?);
        Ok(())
    }

    fn entries() -> ResourceResult<Vec<Entry<MyGraph, LocalLoader>>, MyGraph> {
        load_manifest(E2M)?.entries().collect()
    }
}
