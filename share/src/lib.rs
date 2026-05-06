use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct PagedResult<T> {
    pub total: usize,
    pub items: Vec<T>,
}

impl<T, Item> PagedResult<T>
where
    T: Iterator<Item = Item>,
{
    pub fn new(t: T, total: usize) -> PagedResult<Item> {
        PagedResult {
            total,
            items: t.collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResult<T> {
    pub code: i32,
    pub data: Option<T>,
}

impl<T: Serialize> ApiResult<T> {
    pub const fn with_data(t: T) -> Self {
        ApiResult {
            code: 0,
            data: Some(t),
        }
    }

    pub const fn new(code: i32, data: T) -> Self {
        ApiResult {
            code,
            data: Some(data),
        }
    }
}

#[cfg(feature = "server")]
mod server {
    use axum::{
        http::StatusCode,
        response::{self, IntoResponse},
        Json,
    };
    use serde::Serialize;

    use crate::ApiResult;

    impl<T: Serialize> IntoResponse for ApiResult<T> {
        fn into_response(self) -> response::Response {
            (StatusCode::OK, Json(self)).into_response()
        }
    }

    pub struct ApiError(pub StatusCode, pub anyhow::Error);

    impl ApiError {
        pub fn new(status: StatusCode, msg: &str) -> Self {
            Self(status, anyhow::anyhow!("{}", msg))
        }
    }

    impl<T: Into<anyhow::Error>> From<T> for ApiError {
        fn from(value: T) -> Self {
            Self(StatusCode::INTERNAL_SERVER_ERROR, value.into())
        }
    }

    impl IntoResponse for ApiError {
        fn into_response(self) -> response::Response {
            let mut r = ApiResult::with_data(format!("{}", self.1));
            r.code = 1;
            (self.0, Json(r)).into_response()
        }
    }
}

#[cfg(feature = "server")]
pub use server::ApiError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TingxWord {
    pub word: String,
    pub pinyin: String
}

#[derive(Deserialize, Serialize)]
pub struct CreateTingx {
    pub text: String,
    pub name: String
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GetTingx {
    pub id: String,
    pub name: String,
    pub words: Vec<TingxWord>
}
