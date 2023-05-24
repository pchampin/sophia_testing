//
// MySparqlResult
//

use std::{collections::HashMap, sync::Arc};

use sophia::{
    api::{
        graph::Graph,
        ns::rdf,
        serializer::{Stringifier, TripleSerializer},
        source::TripleSource,
        sparql::{SparqlBindings, SparqlDataset, SparqlResult},
        term::{BnodeId, FromTerm, SimpleTerm, Term, matcher::Any},
        triple::Triple,
    },
    inmem::graph::LightGraph,
    isomorphism::isomorphic_graphs,
    sparql::ResultTerm,
    sparql_client::ResultsDocument,
    term::ArcTerm,
};

#[derive(Clone, Debug)]
pub enum MySparqlResult {
    Bindings(Vec<Vec<(String, ResultTerm)>>),
    Bool(bool),
    Triples(Vec<[SimpleTerm<'static>; 3]>),
}

impl MySparqlResult {
    fn from_bindings<T: SparqlDataset, U: SparqlBindings<T>>(b: U) -> Self {
        let vars: Vec<_> = b.variables().into_iter().map(String::from).collect();
        let kvpairs = b
            .into_iter()
            .filter_map(Result::ok)
            .map(|tuple| {
                vars.iter()
                    .zip(tuple)
                    .filter_map(|(key, val)| {
                        val.map(|term| (key.clone(), ResultTerm::from(ArcTerm::from_term(term))))
                    })
                    .collect()
            })
            .map(|mut vec: Vec<_>| {
                vec.sort_unstable();
                vec
            })
            .collect();
        Self::Bindings(kvpairs)
    }

    fn from_bool(b: bool) -> Self {
        MySparqlResult::Bool(b)
    }

    fn from_triples<T: TripleSource>(ts: T) -> Self {
        MySparqlResult::Triples(ts.collect_triples().unwrap())
    }

    pub fn from_light_graph(g: LightGraph) -> Self {
        let try_single_object = |s, p| {
            g.triples_matching([s], [p], Any)
                .next()
                .map(|res| res.unwrap().o())
        };

        let single_object = |s, p| try_single_object(s, p).unwrap();

        if let Some(res) = g
            .triples_matching(Any, [rdf::type_], [rs::ResultSet])
            .next()
        {
            let result_set = res.unwrap().s();
            if let Some(b) = try_single_object(result_set, rs::boolean) {
                Self::Bool(b.lexical_form().unwrap() == "true")
            } else {
                let mut indexed_bindings: Vec<_> = g
                    .triples_matching([result_set], [rs::solution], Any)
                    .map(|res| {
                        let e = res.unwrap().o();
                        let index: usize = try_single_object(e, rs::index)
                            .map(|o| o.lexical_form().unwrap().parse().unwrap())
                            .unwrap_or(0);
                        let mut bindings: Vec<_> = g
                            .triples_matching([e], [rs::binding], Any)
                            .map(|res| {
                                let b = res.unwrap().o();
                                (
                                    single_object(b, rs::variable)
                                        .lexical_form()
                                        .unwrap()
                                        .to_string(),
                                    ArcTerm::from_term(single_object(b, rs::value)).into(),
                                )
                            })
                            .collect();
                        bindings.sort_unstable();
                        (index, bindings)
                    })
                    .collect();
                indexed_bindings.sort_unstable();
                Self::Bindings(indexed_bindings.into_iter().map(|p| p.1).collect())
            }
        } else {
            Self::from_triples(g.triples())
        }
    }

    pub fn from_sparql_result<T: SparqlDataset>(res: SparqlResult<T>) -> Self {
        match res {
            SparqlResult::Bindings(b) => Self::from_bindings(b),
            SparqlResult::Boolean(b) => Self::from_bool(b),
            SparqlResult::Triples(triples) => Self::from_triples(triples),
        }
    }

    pub fn from_results_doc(doc: ResultsDocument) -> Self {
        match doc {
            ResultsDocument::Boolean { boolean, .. } => Self::from_bool(boolean),
            ResultsDocument::Bindings { doc } => Self::from_bindings(doc),
        }
    }

    pub fn sort(&mut self) {
        if let Self::Bindings(kvpairs) = self {
            kvpairs.sort();
        }
    }

    pub fn compact_debug(&self) -> String {
        match self {
            MySparqlResult::Bindings(vec) => {
                let mut ret = String::from("# Bindings (after pruning extensions)\n");

                fn add_tsv_line(buf: &mut String, idx: &str, txts: impl Iterator<Item = String>) {
                    buf.push_str(idx);
                    for txt in txts {
                        buf.push('\t');
                        buf.push_str(&txt);
                    }
                    buf.push('\n');
                }
                fn serialize_term(term: &ResultTerm) -> String {
                    format!("{:?}", term.inner())
                }

                if !vec.is_empty() {
                    add_tsv_line(&mut ret, "", vec[0].iter().map(|kv| kv.0.clone()));
                    for (i, kvs) in vec.iter().enumerate() {
                        let i = format!("{i:2}");
                        add_tsv_line(&mut ret, &i, kvs.iter().map(|kv| serialize_term(&kv.1)));
                    }
                } else {
                    ret.push_str("(no binding)\n");
                }
                ret
            }
            MySparqlResult::Bool(b) => format!("# Bool\n{b}"),
            MySparqlResult::Triples(vec) => {
                let mut stringifier =
                    sophia::turtle::serializer::turtle::TurtleSerializer::new_stringifier();
                stringifier.serialize_graph(&vec).unwrap();
                format!("#Triple\n{}", stringifier.to_string())
            }
        }
    }

    pub fn smart_compare(&self, expected: &Self) -> Result<(), String> {
        use MySparqlResult::*;
        match (self, expected) {
            (Bindings(vec1), Bindings(vec2)) => {
                let mut err = String::new();
                for (i, (got, exp)) in vec1.iter().zip(vec2).enumerate() {
                    if got.len() < exp.len() {
                        err.push_str(&format!("- row {i} has missing bindings\n"));
                    }
                    let exp: HashMap<_, _> = exp.iter().map(|(k, v)| (k, v)).collect();
                    let mut cmp = TermComparator::new();
                    for (var, vg) in got {
                        if let Some(ve) = exp.get(var) {
                            if !cmp.eq(ve, vg) {
                                err.push_str(&format!(
                                    "- row {i}, expected ?{var} = {:?}\n",
                                    ve.inner()
                                ));
                            }
                        } else {
                            err.push_str(&format!("- row {i} has spurious binding for ?{var}\n"));
                        }
                    }
                }
                if vec1.len() != vec2.len() {
                    err.push_str(&format!(
                        "- got {} rows, expected {}\n",
                        vec1.len(),
                        vec2.len()
                    ));
                }
                if err.is_empty() {
                    Ok(())
                } else {
                    Err(format!("Bindings differ:\n{err}"))
                }
            }
            (Bool(b1), Bool(b2)) => {
                if b1 == b2 {
                    Ok(())
                } else {
                    Err(format!("Got boolean {b2}, expected {b1}"))
                }
            }
            (Triples(g1), Triples(g2)) => match isomorphic_graphs(&g1, &g2) {
                Ok(true) => Ok(()),
                Ok(false) => Err("Graphs are not isoporphic".into()),
                Err(err) => Err(format!("Error while comparing graphs: {err}")),
            },
            _ => Err(format!(
                "Got result of type {}, expected {}",
                self.kind(),
                expected.kind()
            )),
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            MySparqlResult::Bindings(_) => "Bindings",
            MySparqlResult::Bool(_) => "Boolean",
            MySparqlResult::Triples(_) => "Triples",
        }
    }

    pub fn prune_extensions(&mut self, cells: &[(usize, &str)], rows: &[usize]) {
        if let Self::Bindings(bindings) = self {
            for (row, var) in cells {
                bindings[*row].retain(|(key, _)| key != var);
            }

            let mut rows = Vec::from(rows);
            rows.sort_unstable();
            rows.reverse();
            for row in rows {
                bindings.remove(row);
            }
        }
    }
}

/// An object comparing terms, considering any two new bnodes as equal,
/// and remembering which bnodes are equal to which.
struct TermComparator {
    seen_exp_bnodes: HashMap<BnodeId<Arc<str>>, BnodeId<Arc<str>>>,
    seen_got_bnodes: HashMap<BnodeId<Arc<str>>, BnodeId<Arc<str>>>,
}

impl<'a> TermComparator {
    fn new() -> Self {
        Self {
            seen_exp_bnodes: HashMap::new(),
            seen_got_bnodes: HashMap::new(),
        }
    }

    // TODO find a way to recurse from W to ArcTerm and be able to save the bnode labels in the hashmaps

    fn eq(&mut self, exp: &'a ResultTerm, got: &'a ResultTerm) -> bool {
        match (exp.inner(), got.inner()) {
            (ArcTerm::Literal(_), ArcTerm::Literal(_)) => {
                if let (Some(ev), Some(gv)) = (exp.value(), got.value()) {
                    ev.sparql_eq(gv)
                        .unwrap_or(Term::eq(exp.inner(), got.inner()))
                } else {
                    Term::eq(exp.inner(), got.inner())
                }
            }
            (ArcTerm::BlankNode(eb), ArcTerm::BlankNode(gb)) => {
                match (self.seen_exp_bnodes.get(eb), self.seen_got_bnodes.get(gb)) {
                    (None, None) => {
                        self.seen_exp_bnodes.insert(eb.clone(), gb.clone());
                        self.seen_got_bnodes.insert(gb.clone(), eb.clone());
                        true
                    }
                    (Some(gb2), Some(eb2)) if eb == eb2 && gb == gb2 => true,
                    _ => false,
                }
            }
            (ArcTerm::Triple(et), ArcTerm::Triple(gt)) => {
                let [es, ep, eo] = et.as_ref();
                let [gs, gp, go] = gt.as_ref();
                let mut eq = |ea: &ArcTerm, ga: &ArcTerm| {
                    self.eq(&ResultTerm::from(ea.clone()), &ResultTerm::from(ga.clone()))
                };
                eq(es, gs) && eq(ep, gp) && eq(eo, go)
            }
            _ => Term::eq(exp.inner(), got.inner()),
        }
    }
}

mod rs {
    use sophia::api::namespace;

    namespace! {
        "http://www.w3.org/2001/sw/DataAccess/tests/result-set#",
        ResultSet,
        binding,
        boolean,
        index,
        resultVariable,
        solution,
        value,
        variable
    }
}
