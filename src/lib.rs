//! OSI semantic models and **dialect** converters: semantic layer queries → SQL strings.
//!
//! Implementations live under [`dialect`] (for example DuckDB and Databricks SQL).

pub mod dialect;
pub mod schema;
pub mod semantic;

pub use crate::schema::{
    from_json_str, from_yaml_str, read_osi_file, OsiDocument, ReadOsiError,
};
pub use dialect::{databricks::DatabricksDialect, duckdb::DuckDbDialect, Dialect};
pub use semantic::{SemanticModel, SemanticModelQuery};
