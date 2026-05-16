use anyhow::Result;
use sophia::{
    api::{prefix::Prefix, prelude::*},
    inmem::graph::LightGraph,
    iri::Iri,
    turtle::serializer::turtle,
};
use sophia_testing::report::*;

#[expect(dead_code)]
pub fn print(report: TestReport) -> Result<()> {
    print_with(report, ToString::to_string)
}

pub fn print_with<F>(report: TestReport, mut iri_patcher: F) -> Result<()>
where
    F: FnMut(&str) -> String,
{
    let earl_report: LightGraph = report.triples().collect_triples()?;
    turtle_serializer().serialize_graph(&earl_report)?;

    let tested = report.results().len();
    let untested = report
        .results()
        .iter()
        .filter(|r| matches!(r.outcome(), TestOutcome::Untested(_)))
        .count();
    let applicable = report
        .results()
        .iter()
        .filter(|r| !matches!(r.outcome(), TestOutcome::Inapplicable(_)))
        .count();
    let failed: Vec<_> = report
        .results()
        .iter()
        .filter(|r| {
            matches!(
                r.outcome(),
                TestOutcome::CantTell(_) | TestOutcome::Failed(_)
            )
        })
        .collect();
    if !failed.is_empty() {
        eprintln!(
            "❌ The following tests ({}/{tested}) did not pass (failed or can't tell):",
            failed.len()
        );
        for r in failed {
            eprintln!(
                " {} {}  -> {}",
                emoji(r.outcome()),
                r.title(),
                r.test()
                    .map(|iri| iri_patcher(iri.unwrap()))
                    .unwrap_or("??".into())
            );
        }
        std::process::exit(1);
    } else {
        if untested > 0 {
            eprintln!(
                "✔️ {}/{applicable} applicable tests passed ({:.0}%), {} skipped",
                applicable - untested,
                100.0 * (1.0 - (untested as f32 / (applicable as f32))),
                untested,
            );
        } else {
            eprintln!("🎉 All {applicable} applicable tests passed");
        }
        if tested - applicable > 0 {
            eprintln!(" ({} inapplicable tests were ignored)", tested - applicable);
        }
    }
    Ok(())
}

pub fn turtle_serializer() -> turtle::TurtleSerializer<std::io::Stdout> {
    let cfg = turtle::TurtleConfig::new()
        .with_pretty(true)
        .with_own_prefix_map(
            [
                ("dct", "http://purl.org/dc/terms/"),
                ("doap", "http://usefulinc.com/ns/doap#"),
                ("foaf", "http://xmlns.com/foaf/0.1/"),
                ("earl", "https://www.w3.org/ns/earl#"),
                ("xsd", "http://www.w3.org/2001/XMLSchema#"),
                ("rdfs", "http://www.w3.org/2000/01/rdf-schema#"),
            ]
            .iter()
            .map(|(p, i)| {
                (
                    Prefix::new_unchecked(Box::from(*p)),
                    Iri::new_unchecked(Box::from(*i)),
                )
            })
            .collect(),
        );
    turtle::TurtleSerializer::new_with_config(std::io::stdout(), cfg)
}

fn emoji(outcome: &TestOutcome) -> &str {
    match outcome {
        TestOutcome::Passed => "👍",
        TestOutcome::Failed(_) => "👎",
        TestOutcome::CantTell(_) => "🙊",
        TestOutcome::Inapplicable(_) => "🙉",
        TestOutcome::Untested(_) => "🙈",
    }
}
