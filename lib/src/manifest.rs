//! This create defines the [`Manifest`] type and other related types.

use crate::entry::{Entry, EntryResult};
use crate::ns::mf;
use sophia::api::graph::CollectibleGraph;
use sophia::api::ns::{rdf, rdfs};
use sophia::api::prelude::*;
use sophia::resource::resource::ResourceResult;
use sophia::resource::{
    Loader, Resource, ResourceError,
    ResourceErrorKind::{self, GraphError},
};
use std::iter::once;
use std::ops::Deref;

/// A manifest contains a number of test and includes other manifests.
#[derive(Clone, Debug)]
pub struct Manifest<G, L>(Resource<G, L>);

impl<G, L> Manifest<G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    /// Constructor
    pub fn new(rsc: Resource<G, L>) -> ManifestResult<G, L> {
        if !rsc
            .graph()
            .contains(rsc.id().borrow_term(), rdf::type_, mf::Manifest)
            .map_err(|error| GraphError {
                id: rsc.id().clone(),
                error,
            })?
        {
            return Err(ResourceErrorKind::MissingType {
                id: rsc.id().into_term(),
                typ: mf::Manifest.into_term(),
            }
            .into());
        }
        Ok(Manifest(rsc))
    }

    /// Iterate over the manifests included in this manifest.
    pub fn included(&self) -> impl Iterator<Item = ManifestResult<G, L>> + use<G, L> {
        self.get_typed_items::<ManifestDocument<G, L>, _>(mf::include)
            .map(|res| res.and_then(|mdoc| mdoc.manifest()))
    }

    /// Iterate over the direct entries of this manifest.
    ///
    /// This implementation assumes that entries are always described in the same resource as the manifest that contains them,
    /// even if their IRIs are "located" elsewhere.
    /// (this is consistent with all RDF and SPARQL test suite)
    pub fn entries(&self) -> impl Iterator<Item = EntryResult<G, L>> + use<G, L> {
        // self.get_typed_items::<crate::entry::Entry<G, L>, _>(mf::entries)
        let base = self.base().cloned();
        let graph = self.graph().clone();
        let loader = self.loader().clone();
        self.get_term_items(mf::entries).map(move |res| {
            res.map(|i| Resource::new(i, base.clone(), graph.clone(), loader.clone()))
                .and_then(Entry::try_from)
        })
    }

    /// Returns all entries of this manifest (including entries of included manifests)
    ///
    /// This implementation assumes that entries are always described in the same resource as the manifest that contains them,
    /// even if their IRIs are "located" elsewhere.
    /// (this is consistent with all RDF and SPARQL test suite)
    pub fn all_entries(&self) -> impl Iterator<Item = EntryResult<G, L>> + use<G, L> {
        self.entries().chain(self.included().flat_map(
            |res| -> Box<dyn Iterator<Item = EntryResult<G, L>>> {
                match res {
                    Err(e) => Box::new(once(Err(e))),
                    Ok(m) => Box::new(m.all_entries()),
                }
            },
        ))
    }

    /// Return the label of this manifest in the given language (if any)
    pub fn label(&self, lang: &str) -> ResourceResult<Option<String>, G> {
        for t in self.get_all_terms(rdfs::label) {
            let t = t?;
            if let Some(lex) = t.lexical_form()
                && let Some(tag) = t.language_tag()
                && tag.as_str() == lang
            {
                return Ok(Some(lex.to_string()));
            };
        }
        Ok(None)
    }
}

impl<G, L> Deref for Manifest<G, L> {
    type Target = Resource<G, L>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<G, L> TryFrom<Resource<G, L>> for Manifest<G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    type Error = ResourceError<G::Error>;

    fn try_from(value: Resource<G, L>) -> Result<Self, Self::Error> {
        Manifest::new(value)
    }
}

/// Type alias for fallible functions returning a [`Manifest`]
pub type ManifestResult<G, L> = ResourceResult<crate::Manifest<G, L>, G>;

//

/// A manifest document describes exactly one [`Manifest`],
/// which may or may not be the manifesy document itself.
///
/// This distinction is useful in some of the W3C test suites, where the manifest document is not the manifest.
#[derive(Clone, Debug)]
pub struct ManifestDocument<G, L>(Resource<G, L>);

impl<G, L> Deref for ManifestDocument<G, L> {
    type Target = Resource<G, L>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<G, L> TryFrom<Resource<G, L>> for ManifestDocument<G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    type Error = ResourceError<G::Error>;

    fn try_from(value: Resource<G, L>) -> Result<Self, Self::Error> {
        ManifestDocument::new(value)
    }
}

impl<G, L> ManifestDocument<G, L>
where
    G: CollectibleGraph + 'static,
    L: Loader + 'static,
{
    /// Constructor
    pub fn new(rsc: Resource<G, L>) -> ManifestDocumentResult<G, L> {
        Ok(ManifestDocument(rsc))
    }

    /// Get the manifest described by this manifest document
    pub fn manifest(&self) -> ManifestResult<G, L> {
        let manifests = self
            .graph()
            .triples_matching(Any, [rdf::type_], [mf::Manifest])
            .map(|res| res.map(|t| t.to_s()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| GraphError {
                id: self.id().clone(),
                error,
            })?;
        match &manifests[..] {
            [mid] => Manifest::new(Resource::new(
                mid.borrow_term(),
                self.base().cloned(),
                self.graph().clone(),
                self.loader().clone(),
            )),
            [] => Err(ResourceErrorKind::MissingType {
                id: self.id().clone(),
                typ: mf::Manifest.into_term(),
            }
            .into()),
            [..] => Err(ResourceErrorKind::UnexpectedMultipleValueFor {
                id: self.id().clone(),
                predicate: mf::Manifest.into_term(),
            }
            .into()),
        }
    }
}

/// Type alias for fallible functions returning a [`Manifest`]
pub type ManifestDocumentResult<G, L> = ResourceResult<crate::ManifestDocument<G, L>, G>;

#[cfg(test)]
mod test {
    use super::*;
    use crate::{entry::Entry, test::*};

    #[test]
    fn included() -> TestResult {
        let man = load_manifest(E1M)?;
        let sub: Vec<Manifest<MyGraph, _>> = man.included().collect::<Result<_, _>>()?;
        assert_eq!(sub.len(), 2);
        assert!(Term::eq(&sub[0].id(), E2M));
        assert!(Term::eq(&sub[1].id(), E3M));
        assert!(sub[0].included().next().is_none());
        Ok(())
    }

    #[test]
    fn entries() -> TestResult {
        let man = load_manifest(E1M)?;
        let entries: Vec<Entry<MyGraph, _>> = man.entries().collect::<Result<_, _>>()?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name()?, "entry 1.1");

        let man = load_manifest(E2M)?;
        let entries: Vec<Entry<MyGraph, _>> = man.entries().collect::<Result<_, _>>()?;
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name()?, "entry 2.1");
        assert_eq!(entries[1].name()?, "entry 2.2");

        let man = load_manifest(E3M)?;
        let entries: Vec<Entry<MyGraph, _>> = man.entries().collect::<Result<_, _>>()?;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].name()?, "entry 3.1");

        Ok(())
    }

    #[test]
    fn all_entries() -> TestResult {
        let man = load_manifest(E1M)?;
        let entries: Vec<Entry<MyGraph, _>> = man.all_entries().collect::<Result<_, _>>()?;
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].name()?, "entry 1.1");
        assert_eq!(entries[1].name()?, "entry 2.1");
        assert_eq!(entries[2].name()?, "entry 2.2");
        assert_eq!(entries[3].name()?, "entry 3.1");
        Ok(())
    }
}
