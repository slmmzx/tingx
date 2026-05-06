# tingx-fe

Leptos 0.7 CSR + Tailwind CSS 3.4 WASM app. Chinese language flashcard carousel with pinyin/tian-zi-ge display and audio playback.

## Dev commands

Two concurrent watchers needed:

```bash
# Terminal 1
npm run tw          # tailwindcss --watch (scans .rs files too, outputs style.css)

# Terminal 2
trunk serve         # Rust WASM dev server with hot-reload
```

Full build: `trunk build` (requires `style.css` to exist — run Tailwind first).

## Framework quirks

- **Leptos 0.7 CSR** — use `signal()` not `create_signal()`; `RwSignal::new()` not `create_rw_signal()`; `Effect::new()` not `create_effect()`. Signals use `.get()` / `.set()` not call syntax.
- **Tailwind scans `./src/**/*.rs`** — classes in Rust source are detected. Regenerate with `npx tailwindcss -i ./input.css -o ./style.css` after adding new classes.
- **Trunk uses `data-trunk` attributes** in `index.html` to process assets (CSS hashing, WASM loading).
- **`edition = "2024"`** — requires Rust ≥1.85. No toolchain pinning file.

## Architecture

- **Entry**: `src/main.rs` → `mount_to_body(|| view! { <Tingx/> })`.
- **API layer** (`src/api.rs`): `ApiResponse<T> { code: i32, data: Option<T> }`. Mock `fetch_word_list()` returns hardcoded data through a serde round-trip. When adding real API: replace mock, keep response format.
- **API format**: `{"code":0,"data":[...]}` — code=0 success, 1 failure.
- **Data flow**: `Resource` → `word_list` signal → carousel render. `current` signal → `Effect` → `play_card_audio`.
- **Audio**: `WordCard` has no `audio` field. TTS audio is fetched on demand from `GET /api/gen-tts?text={word}`, returns `ApiResponse<String>` where data is hex-encoded MP3. Decode via `api::decode_hex()` → `Blob` → `ObjectURL` → `HtmlAudioElement.play()`.
- **Pre-fetching**: On word list load, audio for current card + next card is fetched asynchronously via `spawn_local`. On each card switch, audio for the new next card is pre-fetched. Results cached in `RwSignal<Vec<Option<String>>>` keyed by card index.
- **Audio lifecycle**: old audio paused on card switch via `RwSignal<Option<HtmlAudioElement>>`. `on_cleanup` in component stops interval + audio. No beep fallback — silent when cache misses (audio still loading).
- **Carousel**: CSS `translateX(calc(-N * 100%))` on flex track with `flex-[0_0_100%]` cards. Peek effect via `clip-path: inset(-999px -48px)` on wrapper (extends visible area 48px each side). `overflow-x-hidden` on page wrapper prevents scrollbar.
- **Loading states**: `Either::Left` (spinner) / `Either::Right` (carousel) from `leptos::either::Either`.

## Conventions

- Text/`&String` in `view!` must be owned (`.to_string()` or `{string_var}` not `{&string_var}`).
- `Effect::new` with `prev: Option<T>` return pattern to skip initial run (used for audio trigger).
- `Closure::forget()` for `setInterval` callbacks; cleanup in `on_cleanup`.
- Interval callback closures must capture owned clones of signals (e.g., `let s = set_current`).
