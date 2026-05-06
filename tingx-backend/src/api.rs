use std::path::Path;

use axum::{
    Json, Router, error_handling::HandleErrorLayer, extract::{DefaultBodyLimit, Query, State}, routing::{get, post}
};
use http::StatusCode;
use pinyin::ToPinyin;
use serde::{Deserialize, Serialize};
use share::{ApiError, ApiResult, TingxWord};
use tokio::{fs, io::{self, AsyncBufReadExt, AsyncReadExt, AsyncWriteExt}};
use tower::ServiceBuilder;
use tower_http::{cors::{Any, CorsLayer}, limit::RequestBodyLimitLayer};
use crate::{AppState, tts::TTS};

pub fn route(state: AppState) -> Router {
    Router::new()
        .route("/api/gen-tts", get(gen_tts))
        .route("/api/create-tingx",post(create_tingx))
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
            })))
    .with_state(state)
}

#[derive(Deserialize, Serialize)]
pub struct GenTTSQuery {
    pub text: String,
}
pub async fn gen_tts(
    State(state): State<AppState>,
    Query(q): Query<GenTTSQuery>
) -> Result<ApiResult<String>,ApiError> {
    let r = state.tts.generate(&q.text).await?;
    Ok(ApiResult::with_data(r))
}


#[derive(Deserialize, Serialize)]
pub struct CreateTingx {
    pub text: String,
    pub name: String
}

pub async fn create_tingx(State(state): State<AppState>,Json(t): Json<CreateTingx>) -> Result<ApiResult<()>,ApiError> {
    let mut p = Path::new(state.tingx_dir.as_ref()).join("test");
    p.add_extension("txt");

    // if fs::try_exists(&p).await? {
    //     return Err(ApiError::new(StatusCode::BAD_REQUEST, &format!("{} 已存在", &t.name)));
    // }

    let f = fs::File::create(p).await?;
    let mut writer = io::BufWriter::new(f);
    writer.write(format!("{}\n", &t.name).as_bytes()).await?;
    writer.write_all(t.text.as_bytes()).await?;
    writer.flush().await?;
    Ok(ApiResult::with_data(()))
}

pub async fn get_word_list(State(state): State<AppState>) -> Result<ApiResult<Vec<TingxWord>>,ApiError> {
    let mut p = Path::new(state.tingx_dir.as_ref()).join("test");
    p.add_extension("txt");

    if !(fs::try_exists(&p).await?) {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, &format!("{} 不存在", "test")));
    }

    let f = fs::File::open(p).await?;
    let mut r = io::BufReader::new(f);
    let mut name = String::new();
    r.read_line(&mut name).await?;
    let mut text = String::new();
    r.read_to_string(&mut text).await?;

    let words = text.split(|c| c == ' ' || c == ',').map(|x|TingxWord{word: x.to_string(), pinyin: x.to_pinyin().fold(String::new(), |mut a,b|{
        if let Some(c) = b {
            a.push_str(c.with_tone());
            a.push_str(" ");
        } 

        a
    })});
    Ok(ApiResult::with_data(words.collect()))
}