use sophia::{
    api::{
        prelude::Graph,
        serializer::{Stringifier, TripleSerializer},
        source::TripleSource,
        term::matcher::Any,
    },
    resource::LocalLoader,
};

use super::*;
use crate::{ns::earl, test::*};

#[test]
fn runner() -> Result<(), Box<dyn std::error::Error>> {
    let report = run_tests();
    let cfg = sophia::turtle::serializer::turtle::TurtleConfig::new().with_pretty(true);
    println!(
        "{}",
        sophia::turtle::serializer::turtle::TurtleSerializer::new_stringifier_with_config(cfg)
            .serialize_triples(report.triples())
            .unwrap()
            .to_string()
    );
    assert_eq!(4, report.results().len());
    assert_eq!(2, report.passed().count());
    assert_eq!(1, report.failed().count());
    assert_eq!(0, report.cant_tell().count());
    assert_eq!(0, report.inapplicable().count());
    assert_eq!(1, report.untested().count());
    assert_eq!(
        "entry 2.1",
        report.failed().next().unwrap().title(),
        "entry 2.1"
    );
    assert_eq!(
        "entry 3.1",
        report.untested().next().unwrap().title(),
        "entry 3.1"
    );
    Ok(())
}

#[test]
fn graph() -> Result<(), Box<dyn std::error::Error>> {
    let graph: MyGraph = run_tests().triples().collect_triples()?;
    assert_eq!(4, graph.triples_matching(Any, [earl::outcome], Any).count());
    assert_eq!(
        2,
        graph
            .triples_matching(Any, [earl::outcome], [earl::passed])
            .count()
    );
    assert_eq!(
        1,
        graph
            .triples_matching(Any, [earl::outcome], [earl::failed])
            .count()
    );
    assert_eq!(
        1,
        graph
            .triples_matching(Any, [earl::outcome], [earl::untested])
            .count()
    );
    Ok(())
}

fn run_tests() -> TestReport {
    TestRunner::<MyGraph, LocalLoader>::new("Testing TestRunner", "John Doe")
        .with_callback(T_ODD, |e| {
            // test that the last digit of this entry's name is odd
            let p = e.name()?.bytes().last().unwrap() - b'0';
            if p % 2 == 1 {
                Ok(crate::report::TestOutcome::Passed)
            } else {
                Ok(crate::report::TestOutcome::Failed(format!(
                    "Not odd: {}",
                    e.name()?
                )))
            }
        })
        .with_callback(T_EVEN, |e| {
            // test that the last digit of this entry's name is even
            let p = e.name()?.bytes().last().unwrap() - b'0';
            if p.is_multiple_of(2) {
                Ok(crate::report::TestOutcome::Passed)
            } else {
                Ok(crate::report::TestOutcome::Failed(format!(
                    "Not even: {}",
                    e.name()?
                )))
            }
        })
        .run(load_manifest(E1M).unwrap())
}
