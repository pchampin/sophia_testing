//! A toolkit for reading W3C test manifests and running the test suites.
//!
//! ```rust
//! # use sophia::api::MownStr;
//! use sophia::inmem::graph::LightGraph;
//! use sophia::iri::Iri;
//! use sophia::resource::{Loader, LocalLoader};
//!
//! use sophia_testing::{
//!     ManifestDocument,
//!     TestOutcome::{Passed, Failed, Inapplicable},
//!     TestRunner,
//! };
//! # pub fn make_loader() -> LocalLoader {
//! #    let ns = Iri::new_unchecked("http://example.org/");
//! #    let ns = ns.map_unchecked(MownStr::from);
//! #    LocalLoader::new(vec![(
//! #        ns,
//! #        std::path::Path::new("test").canonicalize().unwrap().into(),
//! #    )])
//! #    .unwrap()
//! # }
//!
//! # fn test() -> Result<(), Box<dyn std::error::Error>> {
//! # let project = Iri::new_unchecked("x-ex:project");
//! # let assertor = Iri::new_unchecked("x-ex:assertor");
//! let loader = // ... any implementation of Loader
//! # make_loader();
//! let mdoc: ManifestDocument<LightGraph, _> = loader.arced().get_typed(
//!     Iri::new_unchecked_const("http://example.org/manifest.ttl")
//! )?;
//! let manifest = mdoc.manifest()?;
//!
//! let report = TestRunner::new(project, assertor)
//!     .with_callback(
//!         Iri::new_unchecked("http://example.org/ns/TestType1"),
//!         // How to run tests of type TestType1:
//!         |entry| {
//!             let input = entry.action_content()?;
//!             let expected = entry.result_content()?;
//!             let output = input; // TODO actually process input
//!             if output == expected {
//!                 Ok(Passed)
//!             } else {
//!                 Ok(Failed("unexpected result".to_string()))
//!             }
//!         }
//!     )
//!     .with_callback(
//!         Iri::new_unchecked("http://example.org/ns/TestType2"),
//!         // Tests of type TestType2 are skipped,
//!         // because this feature is currently not supported
//!         |entry| {
//!             Ok(Inapplicable("not supported".to_string()))
//!         }
//!     )
//!     .run(manifest);
//!
//! println!("Passed {}/{}",
//!     report.passed().count(),
//!     report.results().len() - report.inapplicable().count(),
//! );
//! # Ok(()) }
//! # test();
//! ```
#![deny(missing_docs)]

pub mod entry;
pub mod manifest;
pub mod ns;
pub mod report;

pub use entry::Entry;
pub use manifest::{Manifest, ManifestDocument};
pub use report::{TestOutcome, TestRunner};

#[cfg(test)]
mod test {
    use crate::manifest::ManifestResult;
    use sophia::{
        api::{MownStr, term::SimpleTerm},
        iri::Iri,
        resource::{Loader, LocalLoader},
    };

    pub const NS: Iri<&str> = Iri::new_unchecked_const("http://example.org/");
    pub const E1: Iri<&str> = Iri::new_unchecked_const("http://example.org/example1.ttl");
    pub const E1M: Iri<&str> = E1;
    pub const E2M: Iri<&str> = Iri::new_unchecked_const("http://example.org/example2.ttl#manifest");
    pub const E3: Iri<&str> = Iri::new_unchecked_const("http://example.org/example3");
    pub const E3M: Iri<&str> = Iri::new_unchecked_const("http://example.org/example3#manifest");

    pub const T_ODD: Iri<&str> = Iri::new_unchecked_const("http://example.org/onto#OddTest");
    pub const T_EVEN: Iri<&str> = Iri::new_unchecked_const("http://example.org/onto#EvenTest");

    pub type MyGraph = Vec<[SimpleTerm<'static>; 3]>;
    pub type TestResult = Result<(), Box<dyn std::error::Error>>;

    pub fn make_loader() -> LocalLoader {
        let ns = NS.map_unchecked(MownStr::from);
        LocalLoader::new(vec![(
            ns,
            std::path::Path::new(env!("CARGO_MANIFEST_PATH"))
                .parent()
                .unwrap()
                .join("test")
                .canonicalize()
                .unwrap(),
        )])
        .unwrap()
    }

    pub fn load_manifest(iri: Iri<&str>) -> ManifestResult<MyGraph, LocalLoader> {
        make_loader().arced().get_typed(iri)
    }
}
