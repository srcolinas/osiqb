use crate::dialect::Dialect;
use crate::semantic::SemanticModelQuery;

/// Databricks SQL dialect converter.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DatabricksDialect;

impl Dialect for DatabricksDialect {
    fn to_sql(&self, _query: &SemanticModelQuery) -> String {
        // Placeholder until semantic query → Databricks SQL lowering is implemented.
        String::from("SELECT 1;")
    }
}
