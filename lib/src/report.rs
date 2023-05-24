//! I define the type [`TestReport`] and ancillary types.
//!
//! A [`TestReport`] can be used to produce an [EARL](https://www.w3.org/ns/earl)
//! as a [`TripleSource`](sophia::api::source::TripleSource).

mod _report;
pub use _report::*;
mod _result;
pub use _result::*;
mod _outcome;
pub use _outcome::*;
mod _runner;
pub use _runner::*;

#[cfg(test)]
mod test;
