//! `main.rs` loads the shared harness (`../common/mod.rs`) under the module name
//! `autocomplete_defined_names`, so `mod common` resolves to this file: it re-exports the
//! harness as `crate::common` and compiles the AutoComplete tests that main.rs's module name
//! would otherwise have loaded.

pub use crate::autocomplete_defined_names::*;

#[path = "autocomplete_defined_names.rs"]
mod autocomplete_defined_names_tests;
