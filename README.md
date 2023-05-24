# Sophia testing
[![Actions Status](https://github.com/pchampin/sophia_testing/actions/workflows/lint_and_test.yml/badge.svg)](https://github.com/pchampin/sophia_testing/actions)
<!--
[![Latest Version](https://img.shields.io/crates/v/sophia_testing.svg)](https://crates.io/crates/sophia_testing)
[![Documentation](https://docs.rs/sophia_testing/badge.svg)](https://docs.rs/sophia_testing/)
-->

This project provides an executable and a library.

The executable `sophia-tests` has two purpose:

* test the [`sophia`] library against the test suites of the relevant [W3C] standards,
* allow for other tools to be tested against the same test suites, via a command-line hooks.
* In both cases, it produces an [EARL report] with the results.


The library `sophia_testing`, underlying the executable above, provides types to:

* read [test manifests](https://www.w3.org/2001/sw/DataAccess/tests/test-manifest#),
* run the tests (provided with custom code implementing the business logic of the tests), and
* produce [EARL report]s of the test execution.

## Quick start

Assuming you have [`sop`](https://github.com/pchampin/sophia-cli) installed,
and a clone of https://github.com/w3c/rdf-tests/ under `./proxy/rdf-test`,
you can type
```
cargo run -- --config examples/nt.yml --assertor your:iri
```
and it will run test `sop` against the N-Triples test suite
(the command line to invoke `sop` is included in the configuration file).

You can override the command used for the tests by passing it on the command line.
For example, assuming that you have [Jena](https://jena.apache.org/)'s `ntriples` installed,
you could test it with:
```
cargo run -- --config examples/nt.yml --assertor your:iri ntriples
```

## Configuration files

The executable accepts configuration files in the YAML format.
See sophia-tests.yml for a documented example.

A set of example configuration files are also provided in the `example` folder.
They can be use to quickly run a given test-suite, by overriding the command line.
Note however that those files assume that you have a local copy of the corresponding github repository,
and you may need to adapt the path.
Note also that some of these files override the results of some tests,
according to [sophia]'s specificities.
If you are testing a different tool, you might want to adapt those.

## Command line

If no `command` argument is provided
(neither in the configuration file nor in the arguments),
or if it is the single string `%sophia`,
then `sophia-tests` runs built-in tests based on [`sophia`] against the given test suites.

Otherwise, for each test, the provided command line will be executed,
after processing the following "magic keyword":

* `%action_iri`: the IRI of the `action` attribute (input file) of the test entry;
   this is useful to set the appropriate base IRI for parsers.

* `%hash_algorithm`: for RDF-CANON tests, the name of the hash algorithm to use
  (defaults to SHA-256, other possible values: SHA-384)

The program will behave differently depending on the type(s) of each test entry,
but the general process is to pass the content of `action` on the standard input of the command,
and to compare the content produced on the standard output to the expected `result` of the test enytry.

For negative/positive syntax tests, the standard output is ignored;
the command is expected to exit with a non-null status for negative tests,
and a null status for positive tests.

### Supported tests

| Tests           | `%sophia` | command line  |
| --------------- | --------- | ------------- |
| N-Triples       | ✅ yes    | ✅ yes        |
| N-Quads         | ✅ yes    | ✅ yes        |
| Turtle          | ✅ yes    | ✅ yes        |
| TriG            | ✅ yes    | ✅ yes        |
| RDF/XML         | ✅ yes    | ✅ yes        |
| RDF Semantics   | ✅ yes    | ❌ not yet    |
| SPARQL Query    | ✅ yes    | ❌ not yet    |
| JSON-LD toRdf   | partial   | ❌ not yet    |
| JSON-LD fromRdf | ✅ yes    | ❌ not yet    |
| RDF-Canon       | ✅ yes    | partial       |

* for JSON-LD toRdf tests in `%sophia`, negative test only check that an error is raised,
  but the exact error code is not checked.

* for RDF-Canon tests in command line, only the tests of the canonical output are performed;
  the tests checking the bnode mappings are skipped.

## Licence

This project is licensed under either or

* Apache License, Version 2.0
  ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* CECILL-B License
  ([LICENSE-CECILL-B](LICENSE-CECILL-B) or https://cecill.info/licences/Licence_CeCILL-B_V1-en.html,
   compatible with BSD)

at your option.

[W3C]: https://www.w3.org/
[`sophia`]: https://crates.io/crates/sophia
[EARL report]: https://www.w3.org/TR/EARL10-Schema/
