# AI integration

## Design

The AI layer is a separate crate, plancrawler-ai, so manual takeoff works without network access or an API key. The crate exposes:

- TakeoffAiProvider: async provider interface.
- PlanPageImage: page image data URL plus drawing/page context.
- TakeoffAnalysis: short summary and a list of proposed takeoff objects.
- OpenAiResponsesClient: adapter for the OpenAI Responses API.

The first proposal schema includes an item name, a geometry kind, confidence, normalized page points (0.0 to 1.0), and rationale. It does not assume a scale and does not calculate a final construction quantity.

## Configuration

Set:

- OPENAI_API_KEY — required bearer token.
- OPENAI_BASE_URL — optional API root; defaults to https://api.openai.com/v1.
- OPENAI_MODEL — optional model; defaults to gpt-6.2-astra.

The client posts to {OPENAI_BASE_URL}/responses. A compatible custom endpoint must accept the Responses API request format and return output messages with output_text content.

## Example

~~~rust
use plancrawler_ai::{
    OpenAiConfig, OpenAiResponsesClient, PlanPageImage, TakeoffAiProvider,
};

async fn analyze(client: &OpenAiResponsesClient, image_data_url: String) -> anyhow::Result<()> {
    let input = PlanPageImage {
        drawing_name: "A-101 Floor Plan".into(),
        page_number: 0,
        image_data_url,
        scale_note: Some("Scale pending manual calibration".into()),
    };

    let analysis = client.analyze_page(&input).await?;
    for proposal in analysis.suggestions {
        println!(
            "{} ({:?}, confidence {:.2}): {}",
            proposal.item_name,
            proposal.kind,
            proposal.confidence,
            proposal.rationale
        );
    }
    Ok(())
}
~~~

The example's anyhow return type is illustrative; applications may use their own error type.

## Human review and safety

Model output is not a measurement authority. Construction documents can be ambiguous, low resolution, revised, or internally inconsistent. Before accepting a proposal:

1. Verify the drawing and page revision.
2. Confirm the proposed object is the correct scope item.
3. Inspect all suggested points against the visible geometry.
4. Calibrate the page or relevant region with a known dimension.
5. Review omissions, duplicates, and confidence.
6. Explicitly approve the proposal before creating a core Measurement.

The current release exposes proposals but does not yet include a desktop approval/reconciliation panel.

## Data handling

The OpenAI adapter sends the page image and the drawing/page context to the configured endpoint. With the default endpoint, that means transmitting the image to OpenAI. Use only documents your organization is authorized to process with that service. A local endpoint can be configured only if it implements the Responses API request/response contract used by the adapter. No local inference server or model weights are shipped in this release.

API keys are read from environment variables and attached as a bearer token. They are never serialized into a project file or logged by the client. Do not put API keys in source code, issue reports, or committed configuration files.

## Future work

- Desktop-side preview and approval of AI proposals.
- Page tiling/cropping for large sheets and high-resolution details.
- OCR, legend and symbol detection, drawing classification, and revision-aware context.
- Provider capability negotiation and a local inference adapter.
- Evaluation fixtures with human-verified annotations and precision/recall measurements.
