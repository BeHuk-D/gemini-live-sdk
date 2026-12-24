# gemini-live-sdk

[![Crates.io](https://img.shields.io/crates/v/gemini-live-sdk.svg)](https://crates.io/crates/gemini-live-sdk)
[![Docs.rs](https://docs.rs/gemini-live-sdk/badge.svg)](https://docs.rs/gemini-live-sdk)

An asynchronous Rust client for the Gemini Live API (`BidiGenerateContent`) over WebSocket.

Features:

- direct connections or SOCKS5 proxy (with or without authentication);
- sending text, audio (PCM16 16 kHz) and video/JPEG frames;
- receiving audio, text, transcriptions, usage metadata, VAD events, tool calls and session resumption updates;
- configuring model parameters: `generationConfig`, voice/language, thinking, media resolution, transcription, VAD, context window compression;
- function calling: `tools` declarations in setup, receiving `toolCall`/`toolCallCancellation`, sending `toolResponse`;
- protocol debug logging only when `debug` level is enabled.

## Requirements

- Rust with edition 2024 support (recent stable).
- For examples and the live test: a Gemini API key. A SOCKS5 proxy is optional (see `.env.example`).

## Quick start

```toml
[dependencies]
gemini-live-sdk = "0.1"
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust
use gemini_live_sdk::models::ServerMessage;
use gemini_live_sdk::socket::SocketBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut socket = SocketBuilder::new(api_key, "gemini-4-live")
        .with_system_instruction("Answer concisely.")
        .with_temperature(0.7)
        .with_voice("Kore")
        .with_language_code("en-US")
        .connect()
        .await?;

    socket.send_turn("Hello!").await?;

    loop {
        match socket.recv().await? {
            ServerMessage::ServerContent { server_content, .. } => {
                if let Some(text) = server_content.output_transcription() {
                    println!("{text}");
                }
                if server_content.is_turn_complete() {
                    break;
                }
            }
            _ => {}
        }
    }

    Ok(())
}
```

`connect()` sends `setup`, waits for `setupComplete`, and only then returns `Socket`.

## Proxy

```rust
use gemini_live_sdk::proxy::Proxy;

let proxy = Proxy::new("host:port").with_auth("user", "password");
let socket = SocketBuilder::new(api_key, model)
    .with_proxy(proxy)
    .connect()
    .await?;
```

Use `Proxy::new("host:port")` without authentication if the proxy does not require credentials.
If `PROXY_ADDR` is not set (or empty), examples and the live test connect directly.

## Sending data

### Text

- `send_text("...")` — `realtimeInput.text`, streaming input.
- `send_turn("...")` — `clientContent` with `turns` and `turnComplete: true`, an explicit turn.

### Audio

Input format — PCM16, 16 kHz, mono, little-endian.

```rust
socket.send_activity_start().await?;
socket.send_audio(pcm_bytes_chunk).await?;
socket.send_activity_end().await?;
```

Methods:

- `send_audio(&[u8])` — encodes PCM as base64 and sends it;
- `send_audio_base64(&str)` — when base64 is already available;
- `send_audio_stream_end()` — end-of-audio-stream signal (`audioStreamEnd`);
- `send_activity_start()` / `send_activity_end()` — manual activity control;
- `with_automatic_activity_detection_disabled()` — disables server-side VAD so `activityStart`/`activityEnd` can be used.

With automatic VAD enabled, the server reacts to speech. A short tone or silence may not be recognized as activity — use speech PCM.

### Video

```rust
socket.send_jpeg_frame(jpeg_bytes).await?;
```

Methods:

- `send_video(bytes, mime_type)` — raw bytes, e.g. `image/jpeg` or `video/*`;
- `send_video_base64(base64, mime_type)`;
- `send_jpeg_frame(jpeg)` — shortcut for `image/jpeg`.

To include realtime video frames in a text turn, enable full-input turn coverage:

```rust
use gemini_live_sdk::payloads::TurnCoverage;

let mut socket = SocketBuilder::new(api_key, model)
    .with_automatic_activity_detection_disabled()
    .with_turn_coverage(TurnCoverage::TurnIncludesAllInput)
    .connect()
    .await?;
```

## Receiving data

`recv()` / `recv_timeout(duration)` return `ServerMessage`:

- `SetupComplete { .. }`
- `ServerContent { server_content, usage_metadata }`
- `UsageMetadata { usage_metadata }`
- `GoAway { go_away }`
- `SessionResumptionUpdate { session_resumption_update }`
- `VoiceActivity { voice_activity }`
- `ToolCall { tool_call }` — `functionCalls` with `id`, `name`, `args`
- `ToolCallCancellation { tool_call_cancellation }` — `ids` to cancel
- `Unknown(serde_json::Value)` — anything not yet modeled

Convenience helpers on `ServerContentData`:

- `audio_chunks() -> Result<Vec<AudioChunk>, _>` — decoded audio chunks (`mime_type`, `data`);
- `audio_bytes() -> Result<Vec<u8>, _>` — concatenated audio bytes;
- `text() -> String` — concatenated text parts of the response;
- `input_transcription()`, `output_transcription()`, `interim_input_transcription() -> Option<&str>`;
- `is_turn_complete()`, `is_interrupted() -> bool`.

On `ServerMessage`: `server_content()` and `is_turn_complete()`.

On `VoiceActivity`: `is_start()`, `is_end()`.

On `InlineData`: `decode() -> Result<Vec<u8>, _>`.

## Model configuration

All settings are assembled into `SetupMessage` (see `src/payloads.rs`) and sent on `connect()`. You can inspect the resulting JSON without connecting via `SocketBuilder::setup_message()`.

### Generation config

```rust
use gemini_live_sdk::payloads::MediaResolution;

let builder = SocketBuilder::new(api_key, model)
    .with_response_modalities(["AUDIO", "TEXT"])
    .with_temperature(0.7)
    .with_top_p(0.9)
    .with_top_k(40)
    .with_max_output_tokens(1024)
    .with_seed(42)
    .with_presence_penalty(0.1)
    .with_frequency_penalty(0.2)
    .with_enable_affective_dialog(true)
    .with_voice("Kore")
    .with_language_code("en-US")
    .with_media_resolution(MediaResolution::Medium);
```

Full control — `with_generation_config(GenerationConfig)`, `with_speech_config(SpeechConfig)`,
`with_thinking_config(ThinkingConfig)`. Supported fields: `temperature`, `topP`, `topK`,
`maxOutputTokens`, `candidateCount`, `seed`, `presencePenalty`, `frequencyPenalty`,
`speechConfig`, `thinkingConfig`, `mediaResolution`, `enableAffectiveDialog`,
`responseModalities`.

### Transcription

Output audio transcription is enabled by default (`outputAudioTranscription: {}`). It can be configured or disabled:

```rust
use gemini_live_sdk::payloads::AudioTranscriptionConfig;

let builder = builder
    .with_input_audio_transcription_config(AudioTranscriptionConfig {
        language_codes: Some(vec!["en-US".to_string()]),
        diarization: Some(true),
        ..Default::default()
    })
    .with_output_audio_transcription_config(AudioTranscriptionConfig {
        mode: Some("SMART".to_string()),
        ..Default::default()
    });
```

Methods: `with_input_audio_transcription()`, `with_input_audio_transcription_config(...)`,
`with_output_audio_transcription_config(...)`, `without_output_audio_transcription()`.

### Realtime input / VAD

```rust
use gemini_live_sdk::payloads::{
    ActivityHandling, AutomaticActivityDetection, EndSensitivity, StartSensitivity, TurnCoverage,
};

let builder = builder
    .with_automatic_activity_detection(AutomaticActivityDetection {
        disabled: false,
        start_of_speech_sensitivity: Some(StartSensitivity::High),
        end_of_speech_sensitivity: Some(EndSensitivity::Low),
        prefix_padding_ms: Some(100),
        silence_duration_ms: Some(500),
    })
    .with_activity_handling(ActivityHandling::StartOfActivityInterrupts)
    .with_turn_coverage(TurnCoverage::TurnIncludesAllInput);
```

Also available: `with_realtime_input_config(...)`, `with_automatic_activity_detection_disabled()`.

### Other settings

- `with_session_resumption(handle)` — resume a session; new handles arrive in `ServerMessage::SessionResumptionUpdate`.
- `with_context_window_compression(ContextWindowCompressionConfig)` — `triggerTokens`, `slidingWindow.targetTokens`.
- `with_proactivity(ProactivityConfig)` — `proactiveAudio`, `proactiveVideo`.
- `with_response_timeout(Duration)` — timeout for waiting for messages and handshake (10 seconds by default).
- `with_idle_keepalive(Duration)` — while `recv()`/`recv_timeout()` waits, automatically sends a 40-ms silent PCM16 frame (16 kHz mono) when no outgoing message has been sent for this duration, preventing Gemini from closing an idle session for client inactivity; zero disables keepalive.

### Function calling

Declare tools in setup and answer `toolCall` messages with `send_tool_response`:

```rust
use gemini_live_sdk::payloads::{FunctionDeclaration, FunctionResponse};
use gemini_live_sdk::models::ServerMessage;
use serde_json::json;

let mut socket = SocketBuilder::new(api_key, model)
    .with_function_declarations(vec![
        FunctionDeclaration::new("get_time", "Current local time")
            .with_parameters(json!({
                "type": "OBJECT",
                "properties": {},
                "required": []
            }))
            .blocking(),
    ])
    .connect()
    .await?;

loop {
    if let ServerMessage::ToolCall { tool_call } = socket.recv().await? {
        let responses = tool_call
            .function_calls
            .iter()
            .map(|call| match call.name.as_str() {
                "get_time" => FunctionResponse::from_call(call, json!({"time": "12:30"})),
                _ => FunctionResponse::from_call(call, json!({"error": "unknown tool"})),
            })
            .collect();
        socket.send_tool_response(responses).await?;
    }
}
```

- `FunctionDeclaration::new(name, description)` plus `with_parameters(...)`, `with_response(...)`, `blocking()` / `non_blocking()`.
- `FunctionResponse::from_call(&call, response)` copies `id` and `name`; non-object response values are wrapped as `{"result": ...}`.
- `FunctionCall.args` is a `serde_json::Value` matching your parameters schema.
- `with_tools(Vec<Tool>)` is available when you need multiple `Tool` objects.

## Logging

The library uses the `log` crate with target `gemini_live_sdk`. Logs are emitted at `debug` level:

- connection and selected proxy (without credentials);
- outgoing and incoming JSON frames (truncated to 512 characters);
- close frames and timeouts.

Nothing is printed without a logger. Examples use `env_logger`, so:

```bash
cargo run --example smoke -- "Hello"
RUST_LOG=debug cargo run --example smoke -- "Hello"
RUST_LOG=gemini_live_sdk=debug cargo run --example smoke -- "Hello"
```

The first command shows only the result, the second shows the full debug log (including `tungstenite` internals), and the third shows only SDK debug logs.

In your own application, attach any `log` logger, e.g. `env_logger`.

## Environment variables

For examples and the live test. See `.env.example` for a template.

| Variable | Purpose |
|---|---|
| `GEMINI_API_KEY` | Gemini API key |
| `GEMINI_MODEL` | Model ID, e.g. `gemini-4-live` |
| `PROXY_ADDR` | Optional SOCKS5 proxy `host:port`; if empty or unset, connect directly |
| `PROXY_USERNAME` | Optional proxy username |
| `PROXY_PASSWORD` | Optional proxy password |

`.env` is listed in `.gitignore`.

## Examples

Run with `cargo run --example <name>`:

- `smoke` — connect, `realtimeInput.text`, print transcription/text/audio:
  ```bash
  cargo run --example smoke -- "Hello"
  ```
- `turn` — `clientContent` turn, temperature/voice/language settings, optional resume handle:
  ```bash
  cargo run --example turn -- "Tell me a joke"
  cargo run --example turn -- "Continue" <resume_handle>
  ```
- `audio` — stream PCM16 16 kHz chunks, `activityStart`/`activityEnd`, decode response audio to a file:
  ```bash
  cargo run --example audio
  cargo run --example audio -- input.pcm output.pcm
  ```
  Uses the bundled speech sample `examples/assets/hi.pcm` by default; saves the response to `response.pcm`.
- `video` — send JPEG frames and ask a question about the image:
  ```bash
  cargo run --example video
  cargo run --example video -- frame.jpg "What is in the picture?"
  ```

## Errors

`WsClientError`:

- `Tls`, `WebSocket`, `Proxy`, `Io` — transport;
- `Serialization` — JSON error;
- `Handshake` — connection closed before `setupComplete`;
- `UnknownResponse` — a different message arrived instead of `setupComplete`;
- `ConnectionClosed(Option<String>)` — the server closed the connection, reason from the Close frame;
- `Timeout` — waiting timed out.

## Tests

Offline serialization/deserialization and configuration tests:

```bash
cargo test
```

Live test (requires `.env`, proxy is optional, marked `#[ignore]`):

```bash
cargo test -- --ignored
```

## Protocol notes

- `ServerContent` may contain `modelTurn`, transcriptions, `turnComplete`, `interrupted` and `usageMetadata` at the same time.
- Response audio usually arrives with `mimeType: "audio/pcm;rate=24000"`, input audio is `audio/pcm;rate=16000`.
- Empty `{}` messages and not-yet-modeled events end up in `ServerMessage::Unknown`.
- Tool responses must match the server `functionCalls[].id`; `toolResponse.functionResponses[].response` is a JSON object.
- For video combined with a text turn, enable `TurnCoverage::TurnIncludesAllInput`.
- `usageMetadata` may arrive as a separate message or together with `serverContent`.
