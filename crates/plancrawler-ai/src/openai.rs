use std::env;

use reqwest::Client;
use serde_json::{json, Value};

use crate::{
    AiError, NormalizedPoint, PlanPageImage, ProposalKind, TakeoffAiProvider,
    TakeoffAnalysis,
};

/// OpenAI Responses API configuration. Keep this value out of serialized project files.
pub struct OpenAiConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
}

impl OpenAiConfig {
    pub fn from_env() -> Result<Self, AiError> {
        let api_key = env::var("OPENAI_API_KEY").map_err(|_| AiError::MissingApiKey)?;
        let base_url = env::var("OPENAI_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com/v1".to_owned());
        let model =
            env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-6.2-astra".to_owned());

        Ok(Self {
            api_key,
            base_url,
            model,
        })
    }
}

pub struct OpenAiResponsesClient {
    config: OpenAiConfig,
    client: Client,
}

impl OpenAiResponsesClient {
    pub fn new(config: OpenAiConfig) -> Result<Self, AiError> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(120))
            .build()?;
        Ok(Self { config, client })
    }

    fn endpoint(&self) -> String {
        format!("{}/responses", self.config.base_url.trim_end_matches('/'))
    }

    fn request_body(&self, page: &PlanPageImage) -> Value {
        let scale_context = page
            .scale_note
            .as_deref()
            .unwrap_or("No verified scale information was provided.");

        let prompt = format!(
            "Review this construction plan page for potential takeoff objects.              Drawing: {}. Page number (zero-based): {}. Scale context: {}.              Identify only visible, reasonably distinct candidate items.              Return normalized coordinates in the supplied image coordinate space:              x and y must each be between 0 and 1, with (0,0) at the upper-left.              Use two or more points for a linear boundary, three or more points              for an area boundary, and exactly one point for a count marker.              Do not infer real-world dimensions or quantities. Do not claim              certainty where linework is ambiguous. Keep confidence between 0              and 1 and explain uncertainty in the rationale. This is an assistive              proposal; a human estimator must verify every item.",
            page.drawing_name, page.page_number, scale_context
        );

        let schema = json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["summary", "suggestions"],
            "properties": {
                "summary": { "type": "string" },
                "suggestions": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "additionalProperties": false,
                        "required": [
                            "item_name", "kind", "confidence", "rationale", "points"
                        ],
                        "properties": {
                            "item_name": { "type": "string" },
                            "kind": {
                                "type": "string",
                                "enum": ["linear", "area", "count", "volume"]
                            },
                            "confidence": {
                                "type": "number",
                                "minimum": 0,
                                "maximum": 1
                            },
                            "rationale": { "type": "string" },
                            "points": {
                                "type": "array",
                                "items": {
                                    "type": "object",
                                    "additionalProperties": false,
                                    "required": ["x", "y"],
                                    "properties": {
                                        "x": {
                                            "type": "number",
                                            "minimum": 0,
                                            "maximum": 1
                                        },
                                        "y": {
                                            "type": "number",
                                            "minimum": 0,
                                            "maximum": 1
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });

        json!({
            "model": self.config.model.as_str(),
            "input": [{
                "role": "user",
                "content": [
                    { "type": "input_text", "text": prompt },
                    {
                        "type": "input_image",
                        "image_url": page.image_data_url.as_str(),
                        "detail": "high"
                    }
                ]
            }],
            "text": {
                "format": {
                    "type": "json_schema",
                    "name": "plancrawler_takeoff_analysis",
                    "strict": true,
                    "schema": schema
                }
            }
        })
    }
}

#[async_trait::async_trait]
impl TakeoffAiProvider for OpenAiResponsesClient {
    async fn analyze_page(&self, page: &PlanPageImage) -> Result<TakeoffAnalysis, AiError> {
        let image_url = page.image_data_url.to_ascii_lowercase();
        if !(image_url.starts_with("data:image/png;base64,")
            || image_url.starts_with("data:image/jpeg;base64,")
            || image_url.starts_with("data:image/webp;base64,"))
        {
            return Err(AiError::InvalidImageDataUrl);
        }

        let response = self
            .client
            .post(self.endpoint())
            .bearer_auth(&self.config.api_key)
            .json(&self.request_body(page))
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(AiError::ApiStatus {
                status: status.as_u16(),
                body,
            });
        }

        let value: Value = serde_json::from_str(&body)?;
        let output_text = extract_output_text(&value).ok_or(AiError::MissingOutputText)?;
        let analysis: TakeoffAnalysis = serde_json::from_str(&output_text)?;
        validate_analysis(&analysis)?;
        Ok(analysis)
    }
}

fn validate_analysis(analysis: &TakeoffAnalysis) -> Result<(), AiError> {
    for (index, proposal) in analysis.suggestions.iter().enumerate() {
        if proposal.item_name.trim().is_empty() {
            return Err(AiError::InvalidProposal(format!(
                "suggestion {index} has an empty item name"
            )));
        }
        if !proposal.confidence.is_finite() || !(0.0..=1.0).contains(&proposal.confidence) {
            return Err(AiError::InvalidProposal(format!(
                "suggestion {index} confidence must be between 0 and 1"
            )));
        }

        let minimum_points = match proposal.kind {
            ProposalKind::Linear => 2,
            ProposalKind::Area | ProposalKind::Volume => 3,
            ProposalKind::Count => 1,
        };
        if proposal.points.len() < minimum_points {
            return Err(AiError::InvalidProposal(format!(
                "suggestion {index} needs at least {minimum_points} point(s)"
            )));
        }
        if proposal.kind == ProposalKind::Count && proposal.points.len() != 1 {
            return Err(AiError::InvalidProposal(format!(
                "count suggestion {index} must contain exactly one point"
            )));
        }

        if proposal.points.iter().any(|point: &NormalizedPoint| {
            !point.x.is_finite()
                || !point.y.is_finite()
                || !(0.0..=1.0).contains(&point.x)
                || !(0.0..=1.0).contains(&point.y)
        }) {
            return Err(AiError::InvalidProposal(format!(
                "suggestion {index} has coordinates outside the normalized page bounds"
            )));
        }
    }
    Ok(())
}

fn extract_output_text(response: &Value) -> Option<String> {
    let output = response.get("output")?.as_array()?;
    let mut pieces = Vec::new();

    for item in output {
        if item.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let Some(content) = item.get("content").and_then(Value::as_array) else {
            continue;
        };
        for block in content {
            if block.get("type").and_then(Value::as_str) == Some("output_text") {
                if let Some(text) = block.get("text").and_then(Value::as_str) {
                    pieces.push(text);
                }
            }
        }
    }

    if pieces.is_empty() {
        None
    } else {
        Some(pieces.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NormalizedPoint, TakeoffProposal};

    #[test]
    fn extracts_output_text_from_response_message() {
        let value = json!({
            "output": [{
                "type": "message",
                "content": [{
                    "type": "output_text",
                    "text": "{\"summary\":\"ok\",\"suggestions\":[]}"
                }]
            }]
        });
        assert_eq!(
            extract_output_text(&value).as_deref(),
            Some("{\"summary\":\"ok\",\"suggestions\":[]}")
        );
    }

    #[test]
    fn ignores_non_message_output_items() {
        let value = json!({
            "output": [{
                "type": "reasoning",
                "summary": []
            }]
        });
        assert_eq!(extract_output_text(&value), None);
    }

    #[test]
    fn validates_normalized_coordinates_and_minimum_geometry_points() {
        let analysis = TakeoffAnalysis {
            summary: "Candidate curb".into(),
            suggestions: vec![TakeoffProposal {
                item_name: "Curb".into(),
                kind: ProposalKind::Linear,
                confidence: 0.9,
                rationale: "A visible curb run".into(),
                points: vec![
                    NormalizedPoint { x: 0.1, y: 0.2 },
                    NormalizedPoint { x: 0.8, y: 0.2 },
                ],
            }],
        };
        assert!(validate_analysis(&analysis).is_ok());

        let invalid = TakeoffAnalysis {
            summary: "Invalid".into(),
            suggestions: vec![TakeoffProposal {
                item_name: "Curb".into(),
                kind: ProposalKind::Linear,
                confidence: 0.9,
                rationale: "Invalid point".into(),
                points: vec![NormalizedPoint { x: 1.2, y: 0.2 }],
            }],
        };
        assert!(validate_analysis(&invalid).is_err());
    }
}
