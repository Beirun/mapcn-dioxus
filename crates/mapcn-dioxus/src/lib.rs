//! Map components for Dioxus, in the spirit of [mapcn](https://mapcn.dev).
//!
//! This crate is a thin wrapper. The code lives in `components/mapcn` at the repository root,
//! where `dx components add` can copy it into a project. Usage is in the README.

#[path = "../../../components/mapcn/mod.rs"]
mod mapcn;

pub use mapcn::*;
