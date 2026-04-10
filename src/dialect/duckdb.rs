use crate::dialect::Dialect;
use crate::semantic::SemanticModelQuery;

/// DuckDB SQL dialect converter.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DuckDbDialect;

impl Dialect for DuckDbDialect {
    fn to_sql(&self, _query: &SemanticModelQuery) -> String {
        // Placeholder until semantic query → DuckDB SQL lowering is implemented.
        String::from("SELECT 1;")
    }
}
