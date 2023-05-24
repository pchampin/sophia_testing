use std::{collections::HashMap, path::PathBuf};

use anyhow::Result;
use regex::Regex;
use serde::Deserialize;
use sophia::{api::MownStr, iri::Iri};
use sophia_testing::TestOutcome;

use crate::files_or_url::FilesOrUrl;

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Config {
    project: Option<Iri<String>>,
    assertor: Option<Iri<String>>,
    #[serde(default)]
    manifests: Vec<String>,
    #[serde(default, with = "serde_regex")]
    regex: Option<Regex>,
    #[serde(default)]
    proxies: Vec<ProxyEntry>,
    #[serde(default)]
    overrides: Vec<OverrideEntry>,
    #[serde(default)]
    command: Vec<String>,
}

impl Config {
    pub fn pop_project(&mut self) -> Option<Iri<String>> {
        self.project.take()
    }

    pub fn pop_assertor(&mut self) -> Option<Iri<String>> {
        self.assertor.take()
    }

    pub fn pop_manifests(&mut self) -> Result<Vec<FilesOrUrl>> {
        self.manifests.drain(..).map(|txt| txt.parse()).collect()
    }

    pub fn pop_regex(&mut self) -> Option<Regex> {
        self.regex.take()
    }

    pub fn pop_proxies(&mut self) -> Vec<(Iri<MownStr<'static>>, PathBuf)> {
        self.proxies.drain(..).map(ProxyEntry::into_pair).collect()
    }

    pub fn pop_overrides(&mut self) -> HashMap<String, TestOutcome> {
        self.overrides
            .drain(..)
            .map(OverrideEntry::into_pair)
            .collect()
    }

    pub fn pop_command(&mut self) -> Vec<String> {
        let mut ret = vec![];
        std::mem::swap(&mut ret, &mut self.command);
        ret
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct ProxyEntry {
    ns: Iri<String>,
    path: PathBuf,
}

impl ProxyEntry {
    fn into_pair(self) -> (Iri<MownStr<'static>>, PathBuf) {
        (self.ns.map_unchecked(Into::into), self.path)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct OverrideEntry {
    test: Iri<String>,
    #[serde(flatten)]
    outcome: OverrideOutcome,
}

impl OverrideEntry {
    pub fn into_pair(self) -> (String, TestOutcome) {
        (self.test.unwrap(), self.outcome.into())
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum OverrideOutcome {
    Failed { fail: String },
    CantTell { canttell: String },
    Inapplicable { inapplicable: String },
    Untested { untested: String },
    Pass { pass: () },
}

impl From<OverrideOutcome> for TestOutcome {
    fn from(value: OverrideOutcome) -> Self {
        match value {
            OverrideOutcome::Pass { .. } => TestOutcome::Passed,
            OverrideOutcome::Failed { fail } => TestOutcome::Failed(fail),
            OverrideOutcome::CantTell { canttell } => TestOutcome::CantTell(canttell),
            OverrideOutcome::Inapplicable { inapplicable } => {
                TestOutcome::Inapplicable(inapplicable)
            }
            OverrideOutcome::Untested { untested } => TestOutcome::Untested(untested),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use TestOutcome::*;
    use test_case::test_case;

    #[test_case("test: https://example.org/test1\npass:", Passed; "pass")]
    #[test_case("test: https://example.org/test1\nfail: msg1", Failed("msg1".into()); "fail")]
    #[test_case("test: https://example.org/test1\ncanttell: msg2", CantTell("msg2".into()); "canttell")]
    #[test_case("test: https://example.org/test1\ninapplicable: msg3", Inapplicable("msg3".into()); "inapplicable")]
    #[test_case("test: https://example.org/test1\nuntested: msg4", Untested("msg4".into()); "untested")]
    fn override_entry(yml: &str, exp: TestOutcome) {
        let got: OverrideEntry = serde_saphyr::from_str(yml).expect("parsing YAML");
        assert_eq!("https://example.org/test1", &got.test);
        assert_eq!(exp, got.outcome.into());
    }

    #[test_case("test: https://example.org/test1"; "no explicit outcome")]
    #[test_case("test: https://example.org/test1\nunknown: msg1"; "unknown outcome")]
    fn override_entry_error(yml: &str) {
        assert!(serde_saphyr::from_str::<OverrideEntry>(yml).is_err());
    }

    #[test]
    fn overrides() {
        let yml = r#"
            - test: https://example.org/test1
              pass:
            - test: https:/:example.org/test2
              inapplicable: deliberately not implemented
        "#;
        let got: Vec<OverrideEntry> = serde_saphyr::from_str(yml).expect("parsing YAML");
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn proxy() {
        let yml = r#"
            - ns: https://example.org/
              path: ./local/example.org
            - ns: https:/:example.com/
              path: ./local/somehere else
        "#;
        let got: Vec<ProxyEntry> = serde_saphyr::from_str(yml).expect("parsing YAML");
        assert_eq!(got.len(), 2);
    }
}
