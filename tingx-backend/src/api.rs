use std::{collections::HashMap, path::Path};

use crate::{AppState, tts::TTS};
use axum::{
    Json, Router,
    error_handling::HandleErrorLayer,
    extract::{DefaultBodyLimit, Query, State},
    routing::{get, post},
};
use base64::{
    Engine, alphabet,
    engine::{self, general_purpose},
};
use http::StatusCode;
use pinyin::ToPinyin;
use serde::{Deserialize, Serialize};
use share::{ApiError, ApiResult, CreateTingx, GetTingx, TingxWord};
use tokio::{
    fs,
    io::{self, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt},
};
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    limit::RequestBodyLimitLayer,
};

pub fn route(state: AppState) -> Router {
    Router::new()
        .route("/api/gen-tts", get(gen_tts))
        .route("/api/tingx", post(create_tingx).get(get_tingxes))
        .route("/api/words", get(get_word_list))
        .layer(DefaultBodyLimit::disable())
        .layer(RequestBodyLimitLayer::new(25 * 1024 * 1024 /* 25mb */))
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any),
        )
        .layer(
            ServiceBuilder::new().layer(HandleErrorLayer::new(|_e| async {
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    ApiResult::with_data("error"),
                )
            })),
        )
        .with_state(state)
}

#[derive(Deserialize, Serialize)]
pub struct GenTTSQuery {
    pub text: String,
}
pub async fn gen_tts(
    State(state): State<AppState>,
    Query(q): Query<GenTTSQuery>,
) -> Result<ApiResult<String>, ApiError> {
    let r = state.tts.generate(&q.text).await?;
    Ok(ApiResult::with_data(r))
}

const CUSTOM_ENGINE: engine::GeneralPurpose =
    engine::GeneralPurpose::new(&alphabet::URL_SAFE, general_purpose::NO_PAD);

pub async fn create_tingx(
    State(state): State<AppState>,
    Json(t): Json<CreateTingx>,
) -> Result<ApiResult<()>, ApiError> {
    let user_id = 1;
    let file_name = CUSTOM_ENGINE.encode(&t.name);
    let mut p = Path::new(state.tingx_dir.as_ref())
        .join(user_id.to_string())
        .join(file_name);
    p.add_extension("txt");

    if fs::try_exists(&p).await? {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            &format!("{} 已存在", &t.name),
        ));
    }

    let f = fs::File::create(p).await?;
    let mut writer = io::BufWriter::new(f);
    writer.write(format!("{}\n", &t.name).as_bytes()).await?;
    writer.write_all(t.text.as_bytes()).await?;
    writer.flush().await?;
    Ok(ApiResult::with_data(()))
}

pub async fn get_tingxes(
    State(state): State<AppState>,
) -> Result<ApiResult<Vec<GetTingx>>, ApiError> {
    let user_id = 1;
    let p = Path::new(state.tingx_dir.as_ref()).join(user_id.to_string());
    let mut read_dir = fs::read_dir(&p).await?;
    let mut tingxs = vec![];
    while let Some(f) = read_dir.next_entry().await? {
        let path = f.path();
        let words = _get_word_list(&path).await?;
        tingxs.push(GetTingx {
            id: path
                .file_prefix()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default(),
            name: words.0,
            words: words.1,
        });
    }

    Ok(ApiResult::with_data(tingxs))
}

pub async fn get_word_list(
    State(state): State<AppState>,
    query: Query<HashMap<String, String>>,
) -> Result<ApiResult<Vec<TingxWord>>, ApiError> {
    let user_id = 1;
    let file_name = query
        .get("id")
        .ok_or(ApiError::new(StatusCode::BAD_REQUEST, "require id "))?;
    let mut p = Path::new(state.tingx_dir.as_ref())
        .join(user_id.to_string())
        .join(file_name);
    p.add_extension("txt");

    if !(fs::try_exists(&p).await?) {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            &format!("{} 不存在", "test"),
        ));
    }
    Ok(ApiResult::with_data(_get_word_list(p).await?.1))
}

async fn _get_word_list(p: impl AsRef<Path>) -> Result<(String, Vec<TingxWord>), ApiError> {
    let f = fs::File::open(p).await?;
    let mut r = io::BufReader::new(f);
    let mut name = String::new();
    r.read_line(&mut name).await?;
    name.pop();
    let mut text = String::new();
    r.read_to_string(&mut text).await?;

    let words = text.split(|c| c == ' ' || c == ',').map(|x| TingxWord {
        word: x.to_string(),
        pinyin: x.to_pinyin().fold(String::new(), |mut a, b| {
            if let Some(c) = b {
                a.push_str(c.with_tone());
                a.push_str(" ");
            }

            a
        }),
    });

    Ok((name, words.collect()))
}
