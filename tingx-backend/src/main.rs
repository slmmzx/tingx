use std::borrow::Cow;

use anyhow::Result;
use tokio::{fs, signal};

use crate::tts::MiniMaxTTS;

mod api;
mod tts;
mod jwt;

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() -> Result<()> {
    env_logger::init();

    let minimax_key = std::env::var("MINIMAX_KEY").expect("MINIMAX_KEY must set");
    let data_dir = std::env::var("DATA_DIR").expect("DATA_DIR must set");
    let state = AppState {
        tts: MiniMaxTTS::new(minimax_key, "speech-2.8-turbo"),
        tingx_dir: data_dir.into()
    };

    if !(fs::try_exists(&state.tingx_dir.as_ref()).await?) {
        fs::create_dir(&state.tingx_dir.as_ref()).await?
    }
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    log::info!("app init process completed");
    axum::serve(listener, api::route(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(Into::into)
}

#[derive(Clone)]
pub struct AppState {
    pub tts: MiniMaxTTS,
    pub tingx_dir: Cow<'static, str>
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
