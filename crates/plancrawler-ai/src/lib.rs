//! AI-provider integration for reviewable construction takeoff proposals.
//!
//! Providers return suggestions only. They do not mutate Project or Measurement data.

mod openai;

pub use openai::{OpenAiConfig, OpenAiResponsesClient};

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("OPENAI_API_KEY is not set")]
    MissingApiKey,
    #[error("page image must be a PNG, JPEG, or WebP data URL")]
    InvalidImageDataUrl,
    #[error("AI proposal is invalid: {0}")]
    InvalidProposal(String),
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("response JSON could not be parsed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("AI endpoint returned HTTP {status}: {body}")]
    ApiStatus { status: u16, body: String },
    #[error("AI response did not contain output_text")]
    MissingOutputText,
}

#[derive(Debug, Clone)]
pub struct PlanPageImage {
    pub drawing_name: String,
    /// Zero-based page index.
    pub page_number: usize,
    /// Base64 data URL, for example data:image/png;base64,...
    pub image_data_url: String,
    pub scale_note: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProposalKind {
    Linear,
    Area,
    Count,
    Volume,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedPoint {
    /// Horizontal coordinate from 0.0 (left) to 1.0 (right).
    pub x: f64,
    /// Vertical coordinate from 0.0 (top) to 1.0 (bottom).
    pub y: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TakeoffProposal {
    pub item_name: String,
    pub kind: ProposalKind,
    pub confidence: f64,
    pub rationale: String,
    pub points: Vec<NormalizedPoint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TakeoffAnalysis {
    pub summary: String,
    pub suggestions: Vec<TakeoffProposal>,
}

#[async_trait]
pub trait TakeoffAiProvider: Send + Sync {
    async fn analyze_page(&self, page: &PlanPageImage) -> Result<TakeoffAnalysis, AiError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proposal_types_round_trip_as_json() {
        let value = TakeoffAnalysis {
            summary: "Two candidate runs".into(),
            suggestions: vec![TakeoffProposal {
                item_name: "Site curb".into(),
                kind: ProposalKind::Linear,
                confidence: 0.82,
                rationale: "Continuous curb edge is visible".into(),
                points: vec![
                    NormalizedPoint { x: 0.1, y: 0.2 },
                    NormalizedPoint { x: 0.8, y: 0.2 },
                ],
            }],
        };
        let serialized = serde_json::to_string(&value).unwrap();
        let decoded: TakeoffAnalysis = serde_json::from_str(&serialized).unwrap();
        assert_eq!(decoded.suggestions[0].kind, ProposalKind::Linear);
        assert_eq!(decoded.suggestions[0].points.len(), 2);
    }
}
