//! Errors from the Markdown/content boundary, independent of any converter crate or MCP error shape.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentError {
    InvalidMarkdown(String),
    InvalidContent(String),
    UnsupportedFormat(String),
    UnsupportedNode(String),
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
