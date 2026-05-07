use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::window;

// const BASE_URL: &str = "http://localhost:3000";
const BASE_URL: &str = "https://dm-h31.tail2acae2.ts.net";
pub use share::ApiResult as ApiResponse;
pub use share::TingxWord as WordCard;
pub use share::GetTingx;

pub fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let hex = hex.trim();
    if hex.len() % 2 != 0 {
        return Err("hex length must be even".into());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

pub async fn fetch_word_list(id: &str) -> Result<Vec<WordCard>, String> {
    let url = format!("{}/api/words?id={}", BASE_URL, id);

    let win = window().ok_or_else(|| "no window".to_string())?;
    let promise = win.fetch_with_str(&url);
    let resp: web_sys::Response = JsFuture::from(promise)
        .await
        .map_err(|e| format!("fetch failed: {:?}", e))?
        .dyn_into()
        .map_err(|_| "not a response".to_string())?;

    let text_promise = resp.text().map_err(|_| "no body".to_string())?;
    let body_value = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("body failed: {:?}", e))?;
    let body = body_value
        .as_string()
        .ok_or_else(|| "body not a string".to_string())?;

    let parsed: ApiResponse<Vec<WordCard>> =
        serde_json::from_str(&body).map_err(|e| e.to_string())?;
    if parsed.code == 0 {
        return parsed.data.ok_or_else(|| "null data".into());
    }
    Err(extract_error_message(&body))
}

pub async fn fetch_tingx_list() -> Result<Vec<GetTingx>, String> {
    let url = format!("{}/api/tingx", BASE_URL);

    let win = window().ok_or_else(|| "no window".to_string())?;
    let promise = win.fetch_with_str(&url);
    let resp: web_sys::Response = JsFuture::from(promise)
        .await
        .map_err(|e| format!("fetch failed: {:?}", e))?
        .dyn_into()
        .map_err(|_| "not a response".to_string())?;

    let text_promise = resp.text().map_err(|_| "no body".to_string())?;
    let body_value = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("body failed: {:?}", e))?;
    let body = body_value
        .as_string()
        .ok_or_else(|| "body not a string".to_string())?;

    let parsed: ApiResponse<Vec<GetTingx>> =
        serde_json::from_str(&body).map_err(|e| e.to_string())?;
    if parsed.code == 0 {
        return parsed.data.ok_or_else(|| "null data".into());
    }
    Err(extract_error_message(&body))
}

pub async fn create_tingx(name: &str, text: &str) -> Result<(), String> {
    let body = serde_json::json!({ "name": name, "text": text });
    let body_str = serde_json::to_string(&body).map_err(|e| e.to_string())?;

    let headers = web_sys::Headers::new().map_err(|_| "headers failed".to_string())?;
    headers
        .set("Content-Type", "application/json")
        .map_err(|_| "set header failed".to_string())?;

    let opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_body(&wasm_bindgen::JsValue::from_str(&body_str));
    opts.set_headers(&headers);

    let request = web_sys::Request::new_with_str_and_init(&format!("{}/api/tingx", BASE_URL), &opts)
        .map_err(|e| format!("request creation failed: {:?}", e))?;

    let win = window().ok_or_else(|| "no window".to_string())?;
    let promise = win.fetch_with_request(&request);
    let resp: web_sys::Response = JsFuture::from(promise)
        .await
        .map_err(|e| format!("fetch failed: {:?}", e))?
        .dyn_into()
        .map_err(|_| "not a response".to_string())?;

    if resp.ok() {
        Ok(())
    } else {
        let text_promise = resp.text().map_err(|_| "no body".to_string())?;
        let body_value = JsFuture::from(text_promise)
            .await
            .map_err(|e| format!("body failed: {:?}", e))?;
        let body = body_value
            .as_string()
            .unwrap_or_default();
        let err_msg = serde_json::from_str::<ApiResponse<String>>(&body)
            .ok()
            .and_then(|r| r.data)
            .unwrap_or_else(|| format!("status {}", resp.status()));
        Err(err_msg)
    }
}

pub async fn fetch_tts(text: &str) -> Result<String, String> {
    let encoded = js_sys::encode_uri_component(text);
    let url = format!("{}/api/gen-tts?text={}", BASE_URL, encoded);

    let win = window().ok_or_else(|| "no window".to_string())?;
    let promise = win.fetch_with_str(&url);
    let resp: web_sys::Response = JsFuture::from(promise)
        .await
        .map_err(|e| format!("fetch failed: {:?}", e))?
        .dyn_into()
        .map_err(|_| "not a response".to_string())?;

    let text_promise = resp.text().map_err(|_| "no body".to_string())?;
    let body_value = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("body failed: {:?}", e))?;
    let body = body_value
        .as_string()
        .ok_or_else(|| "body not a string".to_string())?;

    let parsed: ApiResponse<String> = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    if parsed.code == 0 {
        return parsed.data.ok_or_else(|| "null data".into());
    }
    Err(extract_error_message(&body))
}

fn extract_error_message(body: &str) -> String {
    serde_json::from_str::<ApiResponse<String>>(body)
        .ok()
        .and_then(|r| r.data)
        .unwrap_or_else(|| "request failed".to_string())
}
