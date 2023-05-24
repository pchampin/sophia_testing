//! EARL related namespaces

use sophia::api::namespace;

/// The `mf` namespace as defined at <http://www.w3.org/2001/sw/DataAccess/tests/test-manifest>
pub mod mf {
    use super::*;
    namespace! { "http://www.w3.org/2001/sw/DataAccess/tests/test-manifest#",
        accepted,
        action,
        entries,
        entailmentRegime,
        feature,
        IllFormedLiterals,
        include,
        KnownTypesDefault2Neq,
        LangTagAwareness,
        LaxCardinality,
        Manifest,
        ManifestEntry,
        name,
        NegativeSyntaxTest,
        NegativeSyntaxTest11,
        NegativeUpdateSyntaxTest11,
        notable,
        Notable,
        PositiveSyntaxTest,
        PositiveSyntaxTest11,
        PositiveUpdateSyntaxTest11,
        proposed,
        QueryEvaluationTest,
        recognizedDatatypes,
        rejected,
        Requirement,
        requires,
        result,
        resultCardinality,
        ResultCardinality,
        status,
        StringSimpleLiteralCmp,
        TestStatus,
        unrecognizedDatatypes,
        UpdateEvaluationTest,
        XsdDateOperations
    }
}

/// The `rdft` namespace as defined at <http://www.w3.org/ns/rdftest>
pub mod rdft {
    use super::*;
    namespace! { "http://www.w3.org/ns/rdftest#",
        Approval,
        Approved,
        Rejected,
        Test,
        TestEval,
        TestTrigEval,
        TestTrigNegativeEval,
        TestTurtleEval,
        TestTurtleNegativeEval,
        XMLEval,
        TestSyntax,
        TestNTriplesNegativeSyntax,
        TestNTriplesPositiveSyntax,
        TestNQuadsNegativeSyntax,
        TestNQuadsPositiveSyntax,
        TestTriGNegativeSyntax,
        TestTriGPositiveSyntax,
        TestTurtleNegativeSyntax,
        TestTurtlePositiveSyntax,
        TestXMLNegativeSyntax,
        approval
    }
}

/// The `earl` namespace as defined at <http://www.w3.org/ns/earl>
pub mod earl {
    use super::*;
    namespace! { "http://www.w3.org/ns/earl#",
        Assertion,
        Assertor,
        CannotTell,
        Fail,
        NotApplicable,
        NotTested,
        OutcomeValue,
        Pass,
        Software,
        TestCase,
        TestCriterion,
        TestMode,
        TestRequirement,
        TestResult,
        TestSubject,
        assertedBy,
        automatic,
        cantTell,
        failed,
        inapplicable,
        info,
        mainAssertor,
        manual,
        mode,
        outcome,
        passed,
        pointer,
        result,
        semiAuto,
        subject,
        test,
        undisclosed,
        unknownMode,
        untested
    }
}

/// Used in the SPARQL test manifest
pub mod qt {
    use super::*;
    namespace! { "http://www.w3.org/2001/sw/DataAccess/tests/test-query#",
        data,
        graphData,
        query,
        QueryAsk,
        QueryConstruct,
        QueryDescribe,
        queryForm,
        QuerySelect
    }
}

/// This is just a subset of the Dublin Core vocabuly,
/// containing only the terms used in this implementation.
pub mod dct {
    use super::*;
    namespace! { "http://purl.org/dc/terms/",
        date,
        issued,
        title
    }
}

/// This is just a subset of the FOAF vocabuly,
/// containing only the terms used in this implementation.
pub mod foaf {
    use super::*;
    namespace! { "http://xmlns.com/foaf/0.1/",
        primaryTopic,
        maker
    }
}
