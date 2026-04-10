//! Rust types for the [OSI Core Metadata Specification](https://github.com/open-semantic-interchange/OSI/blob/main/core-spec/osi-schema.json)
//! (version 0.1.1).

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;
use thiserror::Error;
use validator::{Validate, ValidationError};

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct OsiDocument {
    #[validate(custom(function = "validate_osi_version"))]
    pub version: String,

    #[validate(nested)]
    #[validate(length(min = 1, message = "semantic_model must contain at least one model"))]
    pub semantic_model: Vec<SemanticModel>,
}

fn validate_osi_version(version: &str) -> Result<(), ValidationError> {
    if version == "0.1.1" {
        Ok(())
    } else {
        Err(ValidationError::new("osi_version")
            .with_message("version must be \"0.1.1\" per OSI Core Metadata Specification".into()))
    }
}

/// `ai_context`: either a plain string or a structured object (plus arbitrary extra keys per schema).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AiContext {
    Text(String),
    Object(AiContextObject),
}

/// Structured `ai_context` with optional known keys; unknown keys are preserved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiContextObject {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synonyms: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub examples: Option<Vec<String>>,

    #[serde(flatten)]
    pub extra: HashMap<String, JsonValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_time: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Field {
    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dimension: Option<Dimension>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_context: Option<AiContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Dataset {
    pub name: String,

    pub source: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub primary_key: Option<Vec<String>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_keys: Option<Vec<Vec<String>>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_context: Option<AiContext>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub fields: Option<Vec<Field>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[validate(schema(function = "validate_relationship_columns"))]
#[serde(deny_unknown_fields)]
pub struct Relationship {
    pub name: String,

    pub from: String,

    pub to: String,

    #[validate(length(min = 1, message = "from_columns must have at least one column"))]
    pub from_columns: Vec<String>,

    #[validate(length(min = 1, message = "to_columns must have at least one column"))]
    pub to_columns: Vec<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_context: Option<AiContext>,
}

fn validate_relationship_columns(r: &Relationship) -> Result<(), ValidationError> {
    if r.from_columns.len() != r.to_columns.len() {
        return Err(ValidationError::new("relationship_columns")
            .with_message("from_columns and to_columns must have the same length".into()));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Metric {
    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_context: Option<AiContext>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct SemanticModel {
    pub name: String,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ai_context: Option<AiContext>,

    #[validate(length(min = 1, message = "datasets must have at least one dataset"))]
    #[validate(nested)]
    pub datasets: Vec<Dataset>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub relationships: Option<Vec<Relationship>>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub metrics: Option<Vec<Metric>>,
}

#[derive(Debug, Error)]
pub enum ReadOsiError {
    #[error("IO error reading OSI file: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML parse error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("OSI document validation failed: {0}")]
    Validation(#[from] validator::ValidationErrors),
}

/// Reads an OSI document from a path. Uses YAML for `.yaml` / `.yml`, JSON otherwise.
///
/// After deserialization, runs [`validator`] checks aligned with
/// [osi-schema.json](https://github.com/open-semantic-interchange/OSI/blob/main/core-spec/osi-schema.json).
pub fn read_osi_file(path: impl AsRef<Path>) -> Result<OsiDocument, ReadOsiError> {
    let path = path.as_ref();
    let text = fs::read_to_string(path)?;
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    let doc: OsiDocument = match ext.as_deref() {
        Some("yaml") | Some("yml") => serde_yaml::from_str(&text)?,
        Some("json") => serde_json::from_str(&text)?,
        _ => {
            // Default: try YAML first (spec examples are YAML), then JSON.
            serde_yaml::from_str(&text).or_else(|_| serde_json::from_str(&text))?
        }
    };
    doc.validate()?;
    Ok(doc)
}

/// Parse OSI from a YAML string and validate.
pub fn from_yaml_str(yaml: &str) -> Result<OsiDocument, ReadOsiError> {
    let doc: OsiDocument = serde_yaml::from_str(yaml)?;
    doc.validate()?;
    Ok(doc)
}

/// Parse OSI from a JSON string and validate.
pub fn from_json_str(json: &str) -> Result<OsiDocument, ReadOsiError> {
    let doc: OsiDocument = serde_json::from_str(json)?;
    doc.validate()?;
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMAL_YAML: &str = r#"
version: "0.1.1"
semantic_model:
  - name: m
    datasets:
      - name: d
        source: s.t
"#;

    #[test]
    fn minimal_yaml_roundtrip_validate() {
        let doc = from_yaml_str(MINIMAL_YAML).expect("valid");
        assert_eq!(doc.version, "0.1.1");
        assert_eq!(doc.semantic_model.len(), 1);
        assert_eq!(doc.semantic_model[0].name, "m");
    }

    #[test]
    fn wrong_version_fails_validation() {
        let bad = r#"
version: "0.2.0"
semantic_model:
  - name: m
    datasets:
      - name: d
        source: s.t
"#;
        let err = from_yaml_str(bad).unwrap_err();
        assert!(matches!(err, ReadOsiError::Validation(_)));
    }

    #[test]
    fn mismatched_relationship_columns_fail_validation() {
        let yaml = r#"
version: "0.1.1"
semantic_model:
  - name: m
    datasets:
      - name: a
        source: s.a
      - name: b
        source: s.b
    relationships:
      - name: r
        from: a
        to: b
        from_columns: [x, y]
        to_columns: [z]
"#;
        let err = from_yaml_str(yaml).unwrap_err();
        assert!(matches!(err, ReadOsiError::Validation(_)));
    }
}
