//! SQL dialect converters: [`SemanticLayerQuery`](crate::semantic::SemanticLayerQuery) → raw SQL `String`.

use crate::semantic::SemanticModelQuery;

pub mod databricks;
pub mod duckdb;

/// Converts a semantic layer query into a SQL string for a specific engine dialect.
pub trait Dialect {
    fn to_sql(&self, query: &SemanticModelQuery) -> String;
}
