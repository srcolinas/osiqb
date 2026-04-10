//! Semantic model types — the logical layer independent of SQL dialect.

/// A semantic model: entities, relationships, and metrics over physical data (OSI).
pub trait SemanticModel {}

/// A query expressed against the semantic layer (dimensions, measures, filters).
///
/// Shape will follow the OSI spec; this is a placeholder until those types exist.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SemanticModelQuery {}
