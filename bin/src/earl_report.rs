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
    let not_passed: Vec<_> = report
        .results()
        .iter()
        .filter(|r| {
            !matches!(
                r.outcome(),
                TestOutcome::Passed | TestOutcome::Inapplicable(_)
            )
        })
        .collect();
    let applicable = report
        .results()
        .iter()
        .filter(|r| matches!(r.outcome(), TestOutcome::Passed))
        .count();
    if !not_passed.is_empty() {
        eprintln!(
            "The following tests ({}/{tested}) did not pass:",
            not_passed.len()
        );
        for r in not_passed {
            eprintln!(
                " {}  -> {}",
                r.title(),
                r.test()
                    .map(|iri| iri_patcher(iri.unwrap()))
                    .unwrap_or("??".into())
            );
        }
        std::process::exit(1);
    } else {
        eprintln!("All {applicable} applicable tests passed 🎉");
        if applicable < tested {
            eprintln!("({} inapplicable tests were ignored)", tested - applicable);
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
