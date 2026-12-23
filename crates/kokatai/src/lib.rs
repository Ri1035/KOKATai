//! KOKATai shared helpers: data-root resolution, daily logging, and read-only
//! usage queries used by the desktop UI.

pub mod logging;
pub mod paths;
pub mod query;
pub use paths::data_root;

/// Version string such as `v1.0`, sourced from the repository-level VERSION file.
pub fn version() -> &'static str {
    include_str!("../../../VERSION").trim()
}
