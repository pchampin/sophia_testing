use std::{collections::HashMap, error::Error, sync::LazyLock};

use sophia::{
    api::{sparql::SparqlDataset, term::Term},
    iri::Iri,
    sparql::SparqlWrapper,
};
use sophia_testing::TestOutcome;

use crate::sophia_runner::{MyEntry, test_dataset::TestDataset};

mod sparql_entry;
use sparql_entry::*;
mod sparql_result;
use sparql_result::*;

pub fn sparql_query_negative_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    log::trace!(
        "Test {} {}",
        e.id().iri().unwrap(),
        e.name().unwrap_or("".into())
    );
    let empty = TestDataset::new();
    let sparql = SparqlWrapper(&empty);

    let base = Iri::new_unchecked(e.action()?.iri().unwrap().unwrap().to_string());
    let bytes = e.action_content()?.0;
    let txt = String::from_utf8(bytes)?;
    match sparql.prepare_query_with(&txt, base.as_ref()) {
        Err(_) => Ok(TestOutcome::Passed),
        Ok(_) => Ok(TestOutcome::Failed(
            "Expected error, instead parsed query successfully".into(),
        )),
    }
}
pub fn sparql_update_negative_syntax(_e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    Ok(TestOutcome::Inapplicable(
        "SPARQL Update not implemented".into(),
    ))
}

pub fn sparql_query_positive_syntax(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    log::trace!(
        "Test {} {}",
        e.id().iri().unwrap(),
        e.name().unwrap_or("".into())
    );
    let empty = TestDataset::new();
    let sparql = SparqlWrapper(&empty);

    let base = Iri::new_unchecked(e.action()?.iri().unwrap().unwrap().to_string());
    let bytes = e.action_content()?.0;
    let txt = String::from_utf8(bytes)?;
    match sparql.prepare_query_with(&txt, base.as_ref()) {
        Ok(_) => Ok(TestOutcome::Passed),
        Err(err) => Ok(TestOutcome::Failed(format!("{err}"))),
    }
}

pub fn sparq_update_positive_syntax(_e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    Ok(TestOutcome::Inapplicable(
        "SPARQL Update not implemented".into(),
    ))
}

pub fn sparql_query_eval(e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    log::trace!(
        "Test {} {}",
        e.id().iri().unwrap(),
        e.name().unwrap_or("".into())
    );
    let e = SparqlEntry::new(e);
    let action = e.sparql_action()?;
    let base = action.query_iri()?;
    let query_bytes = action.query_content()?.0;
    let query = String::from_utf8(query_bytes)?;
    // TODO there should be a more robust way to determine that...
    let ordered = query.to_ascii_lowercase().contains("order by");

    let ds = action.dataset()?;
    let sparql = SparqlWrapper(&ds);

    let mut exp = e.sparql_result()?;
    log::debug!("Query: {query:#?}");
    let query = sparql.prepare_query_with(&query, base.as_ref())?;
    log::debug!("Algebra: {query:#?}");
    let mut got = MySparqlResult::from_sparql_result(sparql.query(&query)?);
    if !ordered {
        exp.sort();
        got.sort();
    }
    if let Some((cells, rows)) = EXTENSION_RESULTS.get(e.id().iri().unwrap().as_str()) {
        got.prune_extensions(cells, rows);
    }

    match got.smart_compare(&exp) {
        Ok(()) => Ok(TestOutcome::Passed),
        Err(err) => {
            let msg = format!("{err}\n{}\n", got.compact_debug());
            log::error!(
                "Fail {}  --> {}",
                e.name().unwrap_or("".into()),
                e.id().iri().unwrap()
            );
            log::error!("{}", msg);
            Ok(TestOutcome::Failed(msg))
        }
    }
}

pub fn sparql_update_eval(_e: &MyEntry) -> Result<TestOutcome, Box<dyn Error>> {
    Ok(TestOutcome::Inapplicable(
        "SPARQL Update not implemented".into(),
    ))
}

/**********************************/

/// Some tests have more results than expected in the test suite,
/// but those results are compliant with the spec
/// (they correspond to extension points in SPARQL).
///
/// By removing these extended results,
/// we are able to test that the *other* results are still correct.
///
/// The first vec is a list of variable bindings to remove.
/// The second vec is a list of rows to remove entirely.
#[allow(clippy::type_complexity)]
static EXTENSION_RESULTS: LazyLock<HashMap<&str, (Vec<(usize, &'static str)>, Vec<usize>)>> =
    LazyLock::new(|| {
        [
            (
                "http://www.w3.org/2001/sw/DataAccess/tests/data-r2/cast/manifest#cast-dec",
                vec![],
                vec![1],
            ),
            (
                "http://www.w3.org/2009/sparql/docs/tests/data-sparql11/cast/manifest#cast-decimal",
                vec![(19, "decimal"), (23, "decimal"), (26, "decimal")],
                vec![],
            ),
        ]
        .into_iter()
        .map(|(x, y, z)| (x, (y, z)))
        .collect()
    });
