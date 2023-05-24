use std::{fs::read_to_string, path::PathBuf};

use anyhow::{Result, bail};
use clap::Parser;
use clap_verbosity_flag::{InfoLevel, Verbosity};
use log::LevelFilter;
use regex::Regex;
use sophia::{api::term::Term, inmem::graph::LightGraph, iri::Iri, resource::Loader};

mod cmd_runner;
mod config;
mod earl_report;
mod files_or_url;
mod harness_loader;
mod ns;
mod sophia_runner;

use config::Config;
use files_or_url::FilesOrUrl;
use harness_loader::HarnessLoader;
use sophia_testing::ManifestDocument;

/// Run all tests from one or several manifest files.
///
/// This program supports most test types for Linked Data related test suites.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Configuration file.
    /// If absent, `./sophia-tests.yml` will be used if it exists.
    ///
    /// TODO document format of config file
    #[arg(short, long, env = "SOPHIA_TESTING_CONFIG")]
    config: Option<PathBuf>,

    #[command(flatten)]
    verbose: Verbosity<InfoLevel>,

    /// IRI of the project being evaluated.
    /// Overrides the corresponding option of the configuration file.
    ///
    /// This argument must be provided in some way (option, env or config).
    #[arg(short, long, value_parser = |txt: &str| Iri::new(txt.to_string()), env = "SOPHIA_TESTING_PROJECT")]
    project: Option<Iri<String>>,

    /// IRI of the agent endorsing the results
    /// Overrides the corresponding option of the configuration file.
    ///
    /// This argument must be provided in some way (option, env or config).
    #[arg(short, long, value_parser = |txt: &str| Iri::new(txt.to_string()), env = "SOPHIA_TESTING_ASSERTOR")]
    assertor: Option<Iri<String>>,

    /// Manifest containing the tests to run.
    ///
    /// See also `regex`.
    #[arg(short, long = "manifest", name = "manifest")]
    manifests: Vec<FilesOrUrl>,

    /// Will only run tests whose IRI matches the regular expression.
    /// Overrides the corresponding option of the configuration file.
    #[arg(short, long, env = "SOPHIA_TESTING_REGEX")]
    regex: Option<Regex>,

    /// Command to run for each test.
    ///
    /// Omit it or use `%sophia` to test the Sophia library instead.
    ///
    /// See README for a list of "magic keywords" usable as command arguments.
    #[arg(trailing_var_arg = true)]
    command: Vec<String>,
}

static DEFAULT_CFG: &str = "sophia-tests.yml";

fn main() -> Result<()> {
    let mut args = Args::parse();

    let log_level_me = args.verbose.into();
    let log_level_others = quieter1(log_level_me);
    env_logger::builder()
        .format_timestamp(None)
        .filter_level(log_level_others)
        .filter_module("sophia_tests", log_level_me)
        .init();

    // load config file
    let cfgfile = args.config.take().or_else(|| {
        let default = PathBuf::from(DEFAULT_CFG);
        default.exists().then(|| {
            log::info!("found default configuration file {DEFAULT_CFG}");
            default
        })
    });
    let mut config: Config = match &cfgfile {
        Some(cfgfile) => serde_saphyr::from_str(&read_to_string(cfgfile)?)?,
        None => Default::default(),
    };

    // extract arguments from command line or config file
    // and bail if required arguments can not be found anywhere
    let Some(project) = args.project.take().or_else(|| config.pop_project()) else {
        bail!("No 'project' provided");
    };
    let Some(assertor) = args.assertor.take().or_else(|| config.pop_assertor()) else {
        bail!("No 'assertor' provided");
    };
    let Some(manifests) = non_empty(args.manifests, config.pop_manifests()?) else {
        bail!("No 'manifest' provided");
    };
    let regex = args.regex.take().or_else(|| config.pop_regex());
    let mut command = non_empty(args.command, config.pop_command());
    let mut proxy = config.pop_proxies();
    let overrides = config.pop_overrides();
    drop(config); // to ensure we do not use the empty config

    // massage arguments
    if !proxy.is_empty() {
        // NB: the proxy must come from a config file
        let cfgfile = cfgfile.unwrap();
        let base = cfgfile.parent().unwrap().canonicalize()?;
        for (_, path) in &mut proxy {
            *path = base.join(&path)
        }
    }
    if let Some(c) = &command
        && c == &["%sophia"]
    {
        command = None;
    }

    // load manifests and run tests

    let loader = HarnessLoader::new(proxy)?.arced();
    let load_manifest_doc =
        |iri: Iri<String>| -> Result<MyManifestDoc, _> { loader.get_typed(iri) };

    let manifest_docs = manifests
        .into_iter()
        .flatten() // each argument may be a glob pattern
        .inspect(|iri| log::debug!("manifest {iri}"))
        .map(load_manifest_doc)
        .collect::<Result<Vec<_>, _>>()?;

    let manifests = manifest_docs
        .into_iter()
        .map(|md| md.manifest())
        .collect::<Result<Vec<_>, _>>()?;

    let entries = manifests
        .into_iter()
        .flat_map(|m| m.all_entries())
        .collect::<Result<Vec<_>, _>>()?;

    let entries: Box<dyn Iterator<Item = _>> = match regex.as_ref() {
        None => Box::new(entries.into_iter()),
        Some(regex) => Box::new(entries.into_iter().filter(|e| {
            e.id()
                .iri()
                .map(|iri| regex.is_match(&iri))
                .unwrap_or(false)
                || e.name()
                    .ok()
                    .map(|name| regex.is_match(&name))
                    .unwrap_or(false)
        })),
    };

    let report = if let Some(c) = command {
        log::debug!("testing command {}", c.join(" "));
        let mut runner = cmd_runner::new(project, assertor, c, overrides);
        runner.run_entries(entries)
    } else {
        log::debug!("testing sophia library");
        let mut runner = sophia_runner::new(project, assertor, overrides);
        runner.run_entries(entries)
    };
    earl_report::print_with(report, patch_iri)
}

/********************************/

type MyManifestDoc = ManifestDocument<LightGraph, HarnessLoader>;

fn quieter1(lf: LevelFilter) -> LevelFilter {
    match lf {
        LevelFilter::Off => LevelFilter::Off,
        LevelFilter::Error => LevelFilter::Off,
        LevelFilter::Warn => LevelFilter::Error,
        LevelFilter::Info => LevelFilter::Warn,
        LevelFilter::Debug => LevelFilter::Info,
        LevelFilter::Trace => LevelFilter::Debug,
    }
}

fn non_empty<T>(vec1: Vec<T>, vec2: Vec<T>) -> Option<Vec<T>> {
    if !vec1.is_empty() {
        Some(vec1)
    } else if !vec2.is_empty() {
        Some(vec2)
    } else {
        None
    }
}

/// Heuristics to transform the IRI identifying a test
/// to the IRI of the HTML description of that test.
fn patch_iri(iri: &str) -> String {
    iri.replace(
        "http://www.w3.org/2001/sw/DataAccess/tests/data-r2/",
        "https://w3c.github.io/rdf-tests/sparql/sparql10/",
    )
    .replace(
        "http://www.w3.org/2009/sparql/docs/tests/data-sparql11/",
        "https://w3c.github.io/rdf-tests/sparql/sparql11/",
    )
    .replace("-manifest.jsonld#", "-manifest#")
    .replace("/manifest.ttl#", "/#")
    .replace("/manifest#", "/#")
}
