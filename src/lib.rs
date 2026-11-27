#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned by the OnlyOffice Document Server integration.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OnlyOfficeError {
    #[error("server URL '{0}' must start with http:// or https://")]
    InvalidServerUrl(String),

    #[error("document key '{0}' is invalid: must be 1..=128 alphanumeric, '-' or '_' characters")]
    InvalidDocumentKey(String),

    #[error("unsupported file extension '{0}'")]
    UnsupportedExtension(String),

    #[error("JSON serialization error: {0}")]
    JsonError(String),
}

/// OnlyOffice document category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocumentType {
    Word,
    Cell,
    Slide,
}

impl DocumentType {
    pub fn from_extension(ext: &str) -> Result<Self, OnlyOfficeError> {
        match ext.trim().trim_start_matches('.').to_lowercase().as_str() {
            "docx" | "doc" | "odt" | "rtf" | "txt" => Ok(Self::Word),
            "xlsx" | "xls" | "ods" | "csv" => Ok(Self::Cell),
            "pptx" | "ppt" | "odp" => Ok(Self::Slide),
            other => Err(OnlyOfficeError::UnsupportedExtension(other.to_string())),
        }
    }
}

/// Editor permissions mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EditorMode {
    Edit,
    View,
}

/// OnlyOffice Document Server configuration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnlyOfficeConfig {
    pub server_url: String,
    pub callback_url: String,
    pub jwt_enabled: bool,
}

impl OnlyOfficeConfig {
    pub fn new(
        server_url: impl Into<String>,
        callback_url: impl Into<String>,
        jwt_enabled: bool,
    ) -> Result<Self, OnlyOfficeError> {
        let server_url = server_url.into();
        if !(server_url.starts_with("http://") || server_url.starts_with("https://")) {
            return Err(OnlyOfficeError::InvalidServerUrl(server_url));
        }
        Ok(Self {
            server_url,
            callback_url: callback_url.into(),
            jwt_enabled,
        })
    }
}

/// An OnlyOffice Document Server editor session payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentSession {
    pub key: String,
    pub title: String,
    pub file_type: String,
    pub document_url: String,
    pub document_type: DocumentType,
    pub mode: EditorMode,
    pub user_id: String,
    pub user_name: String,
}

impl DocumentSession {
    pub fn new(
        key: impl Into<String>,
        title: impl Into<String>,
        file_type: impl Into<String>,
        document_url: impl Into<String>,
        mode: EditorMode,
        user_id: impl Into<String>,
        user_name: impl Into<String>,
    ) -> Result<Self, OnlyOfficeError> {
        let key = key.into();
        if key.is_empty()
            || key.len() > 128
            || !key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(OnlyOfficeError::InvalidDocumentKey(key));
        }
        let file_type = file_type.into();
        let document_type = DocumentType::from_extension(&file_type)?;
        Ok(Self {
            key,
            title: title.into(),
            file_type,
            document_url: document_url.into(),
            document_type,
            mode,
            user_id: user_id.into(),
            user_name: user_name.into(),
        })
    }

    /// Renders the OnlyOffice Document Server initialization JSON.
    pub fn to_editor_config_json(&self, config: &OnlyOfficeConfig) -> Result<String, OnlyOfficeError> {
        let mode_str = match self.mode {
            EditorMode::Edit => "edit",
            EditorMode::View => "view",
        };
        let payload = serde_json::json!({
            "document": {
                "fileType": self.file_type,
                "key": self.key,
                "title": self.title,
                "url": self.document_url,
            },
            "documentType": self.document_type,
            "editorConfig": {
                "mode": mode_str,
                "callbackUrl": config.callback_url,
                "user": {
                    "id": self.user_id,
                    "name": self.user_name,
                }
            }
        });
        serde_json::to_string_pretty(&payload).map_err(|e| OnlyOfficeError::JsonError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_editor_config_json_generation_aaa() {
        // Arrange
        let cfg = OnlyOfficeConfig::new(
            "https://office.sigmaos.internal",
            "https://api.sigmaos.internal/callback",
            true,
        )
        .unwrap();
        let session = DocumentSession::new(
            "doc_2026_01",
            "Q4-Report.docx",
            "docx",
            "https://storage.sigmaos.internal/Q4-Report.docx",
            EditorMode::Edit,
            "u-1",
            "Sigma User",
        )
        .unwrap();

        // Act
        let json = session.to_editor_config_json(&cfg).expect("render json");

        // Assert
        assert!(json.contains("\"documentType\": \"word\""));
        assert!(json.contains("\"key\": \"doc_2026_01\""));
        assert!(json.contains("\"mode\": \"edit\""));
    }

    #[test]
    fn test_invalid_document_key_rejected_aaa() {
        // Arrange / Act
        let res = DocumentSession::new(
            "bad key with spaces",
            "file.xlsx",
            "xlsx",
            "https://storage.sigmaos.internal/file.xlsx",
            EditorMode::View,
            "u-1",
            "User",
        );

        // Assert
        assert_eq!(
            res,
            Err(OnlyOfficeError::InvalidDocumentKey(
                "bad key with spaces".to_string()
            ))
        );
    }

    #[test]
    fn test_unsupported_extension_rejected_aaa() {
        // Arrange / Act
        let res = DocumentType::from_extension("exe");

        // Assert
        assert_eq!(res, Err(OnlyOfficeError::UnsupportedExtension("exe".to_string())));
    }
}
