//! Errors from the Markdown/content boundary.
//!
//! These are deliberately independent of any converter crate or MCP error shape;
//! call sites decide whether to surface a tool error or a banner.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentError {
    /// Markdown could not be parsed or produced an unusable document.
    InvalidMarkdown(String),
    /// The stored `content` envelope is missing/malformed.
    InvalidContent(String),
    /// The envelope names a format this build does not implement.
    UnsupportedFormat(String),
    /// A node/attribute outside the canonical schema was produced.
    UnsupportedNode(String),
    /// Conversion itself failed (serialization, schema, ...).
    Conversion(String),
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMarkdown(message) => write!(f, "invalid Markdown: {message}"),
            Self::InvalidContent(message) => write!(f, "invalid content: {message}"),
            Self::UnsupportedFormat(format) => write!(f, "unsupported content format: {format}"),
            Self::UnsupportedNode(node) => write!(f, "unsupported content node: {node}"),
            Self::Conversion(message) => write!(f, "content conversion failed: {message}"),
        }
    }
}

impl std::error::Error for ContentError {}
