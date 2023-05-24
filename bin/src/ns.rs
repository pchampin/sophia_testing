use sophia::iri::Iri;

pub fn jsonld_test(suffix: &str) -> Iri<String> {
    Iri::new(format!(
        "https://w3c.github.io/json-ld-api/tests/vocab#{suffix}"
    ))
    .expect("invalid IRI")
}

pub fn rdf_canon_test(suffix: &str) -> Iri<String> {
    Iri::new(format!(
        "https://w3c.github.io/rdf-canon/tests/vocab#{suffix}"
    ))
    .expect("invalid IRI")
}

pub fn rdf_test(suffix: &str) -> Iri<String> {
    Iri::new(format!("http://www.w3.org/ns/rdftest#{suffix}")).expect("invalid IRI")
}

pub fn semantics_test(suffix: &str) -> Iri<String> {
    Iri::new(format!(
        "http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#{suffix}"
    ))
    .expect("invalid IRI")
}

pub fn sparql_test(suffix: &str) -> Iri<String> {
    Iri::new(format!(
        "http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#{suffix}"
    ))
    .expect("invalid IRI")
}
