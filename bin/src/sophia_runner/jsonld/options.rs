use sophia::{
    api::{
        MownStr,
        graph::{CollectibleGraph, Graph},
        namespace,
        ns::{rdf, xsd},
        term::{IriRef, SimpleTerm, Term},
    },
    iri::Iri,
    jsonld::{
        JsonLdOptions, ProcessingMode, RdfDirection, json_ld::RemoteDocumentReference,
        loader::NoLoader, loader_factory::DefaultLoaderFactory,
    },
    resource::{Loader, Resource, ResourceError, ResourceErrorKind, resource::ResourceResult},
};
use sophia_testing::Entry;
use std::{ops::Deref, sync::Arc};

pub fn get_options<G, L>(e: &Entry<G, L>) -> ResourceResult<Option<Options<G, L>>, G>
where
    G: sophia::api::prelude::Graph + CollectibleGraph + 'static,
    L: Loader + Sync + 'static,
{
    e.get_any_typed(jt::option)
}

/// An option object in a JSON-LD test.
#[derive(Clone, Debug)]
pub struct Options<G, L>(Resource<G, L>);

impl<G, L> Options<G, L>
where
    G: Graph + 'static,
    L: Loader,
{
    /// Constructor
    pub fn new(rsc: Resource<G, L>) -> OptionsResult<G, L> {
        Ok(Options(rsc))
    }

    /// The base IRI if any
    pub fn base(&self) -> ResourceResult<Option<Iri<MownStr<'static>>>, G> {
        match self.get_any_term(jt::base)? {
            None => Ok(None),
            Some(SimpleTerm::Iri(iri)) => Ok(Some(Iri::new_unchecked(iri.unwrap()))),
            Some(term) => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    /// The expand context, if any.
    pub fn expand_context(&self) -> ResourceResult<Option<IriRef<MownStr<'static>>>, G> {
        match self.get_any_term(jt::expandContext)? {
            None => Ok(None),
            Some(SimpleTerm::Iri(iri)) => Ok(Some(iri)),
            Some(term) => Err(ResourceErrorKind::UnexpectedKind {
                id: self.id().into_term(),
                predicate: rdf::type_.into_term(),
                found_kind: term.kind(),
            }
            .into()),
        }
    }

    #[expect(dead_code)] // could become useful in the future, or if reused elsewhere
    /// The normative flag (assuming it defaults to true)
    pub fn normative(&self) -> ResourceResult<bool, G> {
        match self.get_any_term(jt::normative)? {
            None => Ok(true),
            Some(value) => self
                .check_literal(&value, xsd::boolean, &["true", "false"], jt::normative)
                .map(|val| val == "true"),
        }
    }

    /// The processin mode (defaulting to jsonLd-1.1)
    pub fn processing_mode(&self) -> ResourceResult<ProcessingMode, G> {
        match self.get_any_term(jt::processingMode)? {
            None => Ok(ProcessingMode::JsonLd1_1),
            Some(value) => self
                .check_literal(
                    &value,
                    xsd::string,
                    &["json-ld-1.0", "json-ld-1.1"],
                    jt::processingMode,
                )
                .map(|val| match val.as_ref() {
                    "json-ld-1.0" => ProcessingMode::JsonLd1_0,
                    "json-ld-1.1" => ProcessingMode::JsonLd1_1,
                    _ => unreachable!(),
                }),
        }
    }

    #[expect(dead_code)] // could become useful in the future, or if reused elsewhere
    /// The generalized RDF flag (assuming it defaults to false)
    pub fn produce_generalized_rdf(&self) -> ResourceResult<bool, G> {
        match self.get_any_term(jt::produceGeneralizedRdf)? {
            None => Ok(false),
            Some(value) => self
                .check_literal(
                    &value,
                    xsd::boolean,
                    &["true", "false"],
                    jt::produceGeneralizedRdf,
                )
                .map(|val| val == "true"),
        }
    }

    /// The RDF direction mode, if any
    pub fn rdf_direction(&self) -> ResourceResult<Option<RdfDirection>, G> {
        match self.get_any_term(jt::rdfDirection)? {
            None => Ok(None),
            Some(value) => self
                .check_literal(
                    &value,
                    xsd::string,
                    &["compound-literal", "i18n-datatype"],
                    jt::rdfDirection,
                )
                .map(|val| match val.as_ref() {
                    "compound-literal" => Some(RdfDirection::CompoundLiteral),
                    "i18n-datatype" => Some(RdfDirection::I18nDatatype),
                    _ => unreachable!(),
                }),
        }
    }

    /// The spec version, if any
    pub fn spec_version(&self) -> ResourceResult<Option<MownStr<'static>>, G> {
        match self.get_any_term(jt::specVersion)? {
            None => Ok(None),
            Some(value) => self
                .check_literal(
                    &value,
                    xsd::string,
                    &["json-ld-1.0", "json-ld-1.1"],
                    jt::specVersion,
                )
                .map(|v| Some(v.to_string().into())),
        }
    }

    /// The useJCS flag (assuming it defaults to false)
    pub fn use_jcs(&self) -> ResourceResult<bool, G> {
        match self.get_any_term(jt::useJCS)? {
            None => Ok(false),
            Some(value) => self
                .check_literal(&value, xsd::boolean, &["true", "false"], jt::useJCS)
                .map(|val| val == "true"),
        }
    }

    /// The useNativeTypes flag (assuming it defaults to false)
    pub fn use_native_types(&self) -> ResourceResult<bool, G> {
        match self.get_any_term(jt::useNativeTypes)? {
            None => Ok(false),
            Some(value) => self
                .check_literal(&value, xsd::boolean, &["true", "false"], jt::useNativeTypes)
                .map(|val| val == "true"),
        }
    }

    /// The useRdfType flag (assuming it defaults to false)
    pub fn use_rdf_type(&self) -> ResourceResult<bool, G> {
        match self.get_any_term(jt::useRdfType)? {
            None => Ok(false),
            Some(value) => self
                .check_literal(&value, xsd::boolean, &["true", "false"], jt::useRdfType)
                .map(|val| val == "true"),
        }
    }

    pub fn into_jsonld_options(
        self,
    ) -> ResourceResult<JsonLdOptions<DefaultLoaderFactory<NoLoader>>, G> {
        let mut ret = JsonLdOptions::default()
            .with_processing_mode(self.processing_mode()?)
            .with_use_native_types(self.use_native_types()?)
            .with_use_rdf_type(self.use_rdf_type()?);
        if let Some(base) = self.base()? {
            ret = ret.with_base(base.map_unchecked(|txt| Arc::from(txt.as_ref())));
        }
        if let Some(iri) = self.expand_context()? {
            let iri = Iri::new_unchecked(Arc::from(iri.as_str()));
            ret = ret.with_expand_context(RemoteDocumentReference::Iri(iri));
        }
        if let Some(rd) = self.rdf_direction()? {
            ret = ret.with_rdf_direction(rd);
        }
        Ok(ret)
    }
}

impl<G: Graph, L> Deref for Options<G, L> {
    type Target = Resource<G, L>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<G, L> TryFrom<Resource<G, L>> for Options<G, L>
where
    G: Graph + 'static,
    L: Loader + 'static,
{
    type Error = ResourceError<G::Error>;

    fn try_from(value: Resource<G, L>) -> Result<Self, Self::Error> {
        Options::new(value)
    }
}

/// Type alias for fallible functions returning an [`Options`]
pub type OptionsResult<G, L> = ResourceResult<Options<G, L>, G>;

pub mod jt {

    use super::*;
    namespace! { "https://w3c.github.io/json-ld-api/tests/vocab#",
        // test types we need to implement
        NegativeEvaluationTest,
        PositiveEvaluationTest,
        PositiveSyntaxTest,
        // additional tests types that we don't need
        // (they are always used in conjunction with the previous ones)
        FromRdfTest,
        ToRdfTest,
        // test properties
        baseIri,
        option,
        requires,
        // options properties
        base, // URL
        expandContext, // URL
        normative, // only when false
        processingMode, // only when json-ld-1.0
        produceGeneralizedRdf, // only when true
        rdfDirection, // string "i18n-datatype" or "compound-literal"
        specVersion, // "json-ld-1.1" or "json-ld-1.0"
        useJCS, // only when true
        useNativeTypes, // only when true
        useRdfType // only when true
    }
}
