//! Settlements, ruins and deep places of new worlds (Gen.Generation.REALMS). Unlike most of build/, Java knows no second version of this:
//! worlds of this kind need the Rust library. region.rs decides where everything lies, the others plan what stands there.
#[cfg(test)]
mod check;
pub mod arch;
pub mod civic;
pub mod kit;
pub mod lattice;
#[allow(dead_code)]
pub mod lib;
pub mod puzzle;
pub mod region;
pub mod ruin;
pub mod town;
pub mod trail;
pub mod vault;
