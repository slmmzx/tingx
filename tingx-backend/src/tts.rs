use std::borrow::Cow;

use futures::{FutureExt, future::BoxFuture};
use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

pub trait TTS: Sync + Send + Clone {
    fn generate(&self, text: &str) -> BoxFuture<'_, Result<String>>;
}

// ---- Request structs ----

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
struct T2aV2Req {
    model: String,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    voice_setting: Option<T2AVoiceSetting>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audio_setting: Option<T2AAudioSetting>,
    #[serde(skip_serializing_if = "Option::is_none")]
    subtitle_enable: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
struct T2AVoiceSetting {
    voice_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    speed: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    vol: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pitch: Option<i32>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
struct T2AAudioSetting {
    #[serde(skip_serializing_if = "Option::is_none")]
    sample_rate: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bitrate: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    channel: Option<i64>,
}

// ---- Response structs ----

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct T2aV2Resp {
    data: T2aV2Data,
    #[serde(default)]
    trace_id: Option<String>,
    #[serde(default)]
    extra_info: Option<ExtraInfo>,
    base_resp: BaseResp,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct T2aV2Data {
    audio: String,
    status: i32,
    #[serde(default)]
    subtitle_file: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct ExtraInfo {
    #[serde(default)]
    audio_length: Option<i64>,
    #[serde(default)]
    audio_sample_rate: Option<i64>,
    #[serde(default)]
    audio_size: Option<i64>,
    #[serde(default)]
    bitrate: Option<i64>,
    #[serde(default)]
    audio_format: Option<String>,
    #[serde(default)]
    audio_channel: Option<i64>,
    #[serde(default)]
    invisible_character_ratio: Option<f64>,
    #[serde(default)]
    usage_characters: Option<i64>,
    #[serde(default)]
    word_count: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
struct BaseResp {
    status_code: i64,
    #[serde(default)]
    status_msg: String,
}

// ---- MiniMaxTTS ----

#[derive(Clone)]
pub struct MiniMaxTTS {
    client: Client,
    key: Cow<'static, str>,
    model: Cow<'static, str>,
    voice_id: Cow<'static, str>,
}

impl MiniMaxTTS {
    pub fn new(key: impl Into<Cow<'static, str>>, model: impl Into<Cow<'static, str>>) -> Self {
        Self {
            client: Client::new(),
            key: key.into(),
            model: model.into(),
            voice_id: Cow::Borrowed("Chinese (Mandarin)_Kind-hearted_Elder"),
        }
    }
}

impl TTS for MiniMaxTTS {
    fn generate(&self, text: &str) -> BoxFuture<'_, Result<String>> {
        let model = self.model.clone();
        let key = self.key.clone();
        let voice_id = self.voice_id.clone();
        let client = self.client.clone();
        let text = text.to_string();

        async move {
            let req = T2aV2Req {
                model: model.to_string(),
                text,
                stream: Some(false),
                voice_setting: Some(T2AVoiceSetting {
                    voice_id: voice_id.to_string(),
                    speed: Some(1.0),
                    vol: Some(1.0),
                    pitch: Some(0),
                }),
                audio_setting: Some(T2AAudioSetting {
                    sample_rate: Some(32000),
                    bitrate: Some(32000),
                    format: Some("mp3".to_string()),
                    channel: Some(1),
                }),
                subtitle_enable: Some(false),
            };

            let resp = client
                .post("https://api.minimaxi.com/v1/t2a_v2")
                .header("Authorization", format!("Bearer {}", key))
                .header("Content-Type", "application/json")
                .json(&req)
                .send()
                .await?
                .json::<T2aV2Resp>()
                .await?;

            if resp.base_resp.status_code != 0 {
                anyhow::bail!(
                    "MiniMax API error ({}): {}",
                    resp.base_resp.status_code,
                    resp.base_resp.status_msg
                );
            }

            Ok(resp.data.audio)
        }
        .boxed()
    }
}

mod test {
    use tokio::{fs, io::{self, AsyncWriteExt}};

use crate::tts::{MiniMaxTTS, TTS};

    #[test]
    pub fn test_minmax_tts() {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let tts = MiniMaxTTS::new("sk-api-a3yXJlnizbT_DpQSZhXz0OF9l4sv_345dHikih2YnRoJczdE9ZIf15lpRqEU7ORRq6aX54q2x4GjhIRg7sNM7YAfUSxynGGZ20SgHq86Hf3jK5knqpfN2uI", "speech-2.8-turbo");
        rt.block_on(async move {
            let r = tts.generate("王八").await.unwrap();
            println!("--- {}",&r);
            let audio_bytes = hex::decode(r).unwrap();
            let mut f = fs::File::create("t.mp3").await.unwrap();
            f.write_all(&audio_bytes).await.unwrap();
        })
    }
}