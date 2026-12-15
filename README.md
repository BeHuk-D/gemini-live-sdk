# gemini-live-sdk

Асинхронный Rust-клиент для Gemini Live API (`BidiGenerateContent`) поверх WebSocket.

Умеет:

- подключаться напрямую или через SOCKS5-прокси (с авторизацией и без);
- отправлять текст, аудио (PCM16 16 кГц) и видео/JPEG-кадры;
- принимать аудио, текст, транскрипции, usage-метаданные, события VAD и session resumption;
- настраивать параметры модели: `generationConfig`, голос/язык, thinking, media resolution, транскрипцию, VAD, сжатие контекста;
- писать отладочные логи протокола только при включённом `debug`-уровне.

## Требования

- Rust с поддержкой edition 2024 (свежий stable).
- Для примеров и живого теста — API-ключ Gemini и SOCKS5-прокси (см. `.env.example`).

## Быстрый старт

```toml
[dependencies]
gemini-live-sdk = { path = "../google-live-api-rs" }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust
use gemini_live_sdk::models::ServerMessage;
use gemini_live_sdk::socket::SocketBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut socket = SocketBuilder::new(api_key, "gemini-4-live")
        .with_system_instruction("Отвечай кратко.")
        .with_temperature(0.7)
        .with_voice("Kore")
        .with_language_code("ru-RU")
        .connect()
        .await?;

    socket.send_turn("Привет!").await?;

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

`connect()` отправляет `setup`, дожидается `setupComplete` и только потом возвращает `Socket`.

## Прокси

```rust
use gemini_live_sdk::proxy::Proxy;

let proxy = Proxy::new("host:port").with_auth("user", "password");
let socket = SocketBuilder::new(api_key, model)
    .with_proxy(proxy)
    .connect()
    .await?;
```

Без авторизации достаточно `Proxy::new("host:port")`.

## Отправка данных

### Текст

- `send_text("...")` — `realtimeInput.text`, стриминговый ввод.
- `send_turn("...")` — `clientContent` с `turns` и `turnComplete: true`, явный ход.

### Аудио

Входной формат — PCM16, 16 кГц, моно, little-endian.

```rust
socket.send_activity_start().await?;
socket.send_audio(pcm_bytes_chunk).await?;
socket.send_activity_end().await?;
```

Методы:

- `send_audio(&[u8])` — кодирует PCM в base64 и отправляет;
- `send_audio_base64(&str)` — если base64 уже готов;
- `send_audio_stream_end()` — сигнал конца аудиопотока (`audioStreamEnd`);
- `send_activity_start()` / `send_activity_end()` — ручное управление активностью;
- `with_automatic_activity_detection_disabled()` — отключает серверный VAD, чтобы использовать `activityStart`/`activityEnd`.

При включённом автоматическом VAD сервер реагирует на речь. Короткий тон/тишина могут не распознаваться как активность — используйте речевой PCM.

### Видео

```rust
socket.send_jpeg_frame(jpeg_bytes).await?;
```

Методы:

- `send_video(bytes, mime_type)` — сырые байты, например `image/jpeg` или `video/*`;
- `send_video_base64(base64, mime_type)`;
- `send_jpeg_frame(jpeg)` — сокращение для `image/jpeg`.

Чтобы кадры realtime-видео попали в текстовый ход, включите покрытие всего ввода:

```rust
use gemini_live_sdk::payloads::TurnCoverage;

let mut socket = SocketBuilder::new(api_key, model)
    .with_automatic_activity_detection_disabled()
    .with_turn_coverage(TurnCoverage::TurnIncludesAllInput)
    .connect()
    .await?;
```

## Приём данных

`recv()` / `recv_timeout(duration)` возвращают `ServerMessage`:

- `SetupComplete { .. }`
- `ServerContent { server_content, usage_metadata }`
- `UsageMetadata { usage_metadata }`
- `GoAway { go_away }`
- `SessionResumptionUpdate { session_resumption_update }`
- `VoiceActivity { voice_activity }`
- `Unknown(serde_json::Value)` — всё, что пока не описано моделью

Удобные хелперы `ServerContentData`:

- `audio_chunks() -> Result<Vec<AudioChunk>, _>` — декодированные аудио-чанки (`mime_type`, `data`);
- `audio_bytes() -> Result<Vec<u8>, _>` — склеенные байты аудио;
- `text() -> String` — склеенный текст частей ответа;
- `input_transcription()`, `output_transcription()`, `interim_input_transcription() -> Option<&str>`;
- `is_turn_complete()`, `is_interrupted() -> bool`.

У `ServerMessage`: `server_content()` и `is_turn_complete()`.

У `VoiceActivity`: `is_start()`, `is_end()`.

У `InlineData`: `decode() -> Result<Vec<u8>, _>`.

## Настройка модели

Все параметры собираются в `SetupMessage` (см. `src/payloads.rs`) и отправляются при `connect()`. Посмотреть итоговый JSON без подключения можно через `SocketBuilder::setup_message()`.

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
    .with_language_code("ru-RU")
    .with_media_resolution(MediaResolution::Medium);
```

Полный доступ — `with_generation_config(GenerationConfig)`, `with_speech_config(SpeechConfig)`,
`with_thinking_config(ThinkingConfig)`. Поддерживаются поля `temperature`, `topP`, `topK`,
`maxOutputTokens`, `candidateCount`, `seed`, `presencePenalty`, `frequencyPenalty`,
`speechConfig`, `thinkingConfig`, `mediaResolution`, `enableAffectiveDialog`,
`responseModalities`.

### Транскрипция

По умолчанию включена транскрипция аудио-ответа (`outputAudioTranscription: {}`). Её можно
настроить или отключить:

```rust
use gemini_live_sdk::payloads::AudioTranscriptionConfig;

let builder = builder
    .with_input_audio_transcription_config(AudioTranscriptionConfig {
        language_codes: Some(vec!["ru-RU".to_string()]),
        diarization: Some(true),
        ..Default::default()
    })
    .with_output_audio_transcription_config(AudioTranscriptionConfig {
        mode: Some("SMART".to_string()),
        ..Default::default()
    });
```

Методы: `with_input_audio_transcription()`, `with_input_audio_transcription_config(...)`,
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

Также доступны `with_realtime_input_config(...)`, `with_automatic_activity_detection_disabled()`.

### Прочее

- `with_session_resumption(handle)` — продолжить сессию; новые handle приходят в `ServerMessage::SessionResumptionUpdate`.
- `with_context_window_compression(ContextWindowCompressionConfig)` — `triggerTokens`, `slidingWindow.targetTokens`.
- `with_proactivity(ProactivityConfig)` — `proactiveAudio`, `proactiveVideo`.
- `with_response_timeout(Duration)` — таймаут ожидания сообщений и handshake (по умолчанию 10 секунд).

## Логирование

Библиотека использует крейт `log` и target `gemini_live_sdk`. Логи пишутся на уровне `debug`:

- подключение и выбранный прокси (без кредов);
- отправленные и полученные JSON-фреймы (обрезаются до 512 символов);
- Close-фреймы и таймауты.

По умолчанию без логгера ничего не выводится. В примерах подключён `env_logger`, поэтому:

```bash
cargo run --example smoke -- "Привет"
RUST_LOG=debug cargo run --example smoke -- "Привет"
RUST_LOG=gemini_live_sdk=debug cargo run --example smoke -- "Привет"
```

Первая команда показывает только результат, вторая — полный debug-лог (включая внутренние логи `tungstenite`), третья — только debug-логи SDK.

В своём приложении подключите любой `log`-логгер, например `env_logger`.

## Переменные окружения

Для примеров и живого теста. Шаблон — в `.env.example`.

| Переменная | Назначение |
|---|---|
| `GEMINI_API_KEY` | API-ключ Gemini |
| `GEMINI_MODEL` | ID модели, например `gemini-4-live` |
| `PROXY_ADDR` | SOCKS5-прокси `host:port` (обязателен для примеров/теста) |
| `PROXY_USERNAME` | Логин прокси (опционально) |
| `PROXY_PASSWORD` | Пароль прокси (опционально) |

`.env` добавлен в `.gitignore`.

## Примеры

Запускаются через `cargo run --example <name>`:

- `smoke` — подключение, `realtimeInput.text`, вывод транскрипции/текста/аудио:
  ```bash
  cargo run --example smoke -- "Привет"
  ```
- `turn` — `clientContent`-ход, настройки temperature/голоса/языка, опциональный resume-handle:
  ```bash
  cargo run --example turn -- "Расскажи шутку"
  cargo run --example turn -- "Продолжим" <resume_handle>
  ```
- `audio` — стриминг PCM16 16 кГц чанками, `activityStart`/`activityEnd`, декодирование ответного аудио в файл:
  ```bash
  cargo run --example audio
  cargo run --example audio -- input.pcm output.pcm
  ```
  По умолчанию используется встроенный речевой сэмпл `examples/assets/hi.pcm`; ответ сохраняется в `response.pcm`.
- `video` — отправка JPEG-кадров и вопрос по изображению:
  ```bash
  cargo run --example video
  cargo run --example video -- frame.jpg "Что на картинке?"
  ```

## Ошибки

`WsClientError`:

- `Tls`, `WebSocket`, `Proxy`, `Io` — транспорт;
- `Serialization` — ошибка JSON;
- `Handshake` — соединение закрыто до `setupComplete`;
- `UnknownResponse` — вместо `setupComplete` пришло другое сообщение;
- `ConnectionClosed(Option<String>)` — сервер закрыл соединение, причина из Close-фрейма;
- `Timeout` — превышен таймаут ожидания.

## Тесты

Офлайн-тесты сериализации/десериализации и конфигурации:

```bash
cargo test
```

Живой тест (требует `.env` и прокси, помечен `#[ignore]`):

```bash
cargo test -- --ignored
```

## Заметки по протоколу

- `ServerContent` может одновременно содержать `modelTurn`, транскрипции, `turnComplete`, `interrupted` и `usageMetadata`.
- Аудио-ответ обычно приходит с `mimeType: "audio/pcm;rate=24000"`, входное аудио — `audio/pcm;rate=16000`.
- Пустые `{}` и ещё не описанные события (например, `toolCall`) попадают в `ServerMessage::Unknown`.
- Для видео в паре с текстовым ходом включайте `TurnCoverage::TurnIncludesAllInput`.
- `usageMetadata` может прийти как отдельным сообщением, так и вместе с `serverContent`.
