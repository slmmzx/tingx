use leptos::either::Either;
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::path;
use wasm_bindgen::prelude::*;
use web_sys::window;

use api::WordCard;

mod api;
mod create_tingx;

fn main() {
    mount_to_body(|| {
        view! {
            <Router>
                <Routes fallback=|| view! { <div>"Not Found"</div> }>
                    <Route path=path!("") view=Tingx />
                    <Route path=path!("create-tingx") view=create_tingx::CreateTingx />
                </Routes>
            </Router>
        }
    })
}

fn play_hex_audio(hex: &str, prev_audio: &RwSignal<Option<web_sys::HtmlAudioElement>>) {
    if let Some(old) = prev_audio.try_update(|a| a.take()).flatten() {
        let _ = old.pause();
    }

    if let Ok(bytes) = api::decode_hex(hex) {
        let arr = js_sys::Uint8Array::from(bytes.as_slice());
        let parts = js_sys::Array::new();
        parts.push(&arr);
        if let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(parts.as_ref()) {
            let url = web_sys::Url::create_object_url_with_blob(&blob).unwrap();
            let audio = web_sys::HtmlAudioElement::new().unwrap();
            audio.set_src(&url);
            let _ = audio.play();
            let url_clone = url.clone();
            let on_end: Closure<dyn FnMut()> = Closure::new(move || {
                _ = web_sys::Url::revoke_object_url(&url_clone);
            });
            audio.set_onended(Some(on_end.as_ref().unchecked_ref()));
            on_end.forget();
            prev_audio.set(Some(audio));
        }
    }
}

fn prefetch_audio(
    index: usize,
    word: &str,
    audio_cache: &RwSignal<Vec<Option<String>>>,
    current: ReadSignal<usize>,
    prev_audio: &RwSignal<Option<web_sys::HtmlAudioElement>>,
    playing: ReadSignal<bool>,
) {
    let cache = audio_cache.clone();
    let cur = current;
    let pa = prev_audio.clone();
    let py = playing;
    let word = word.to_string();
    leptos::task::spawn_local(async move {
        if let Ok(hex) = api::fetch_tts(&word).await {
            cache.update(|c| {
                if index < c.len() {
                    c[index] = Some(hex.clone());
                }
            });
            if cur.get_untracked() == index && py.get_untracked() {
                play_hex_audio(&hex, &pa);
            }
        }
    });
}

fn play_card_audio(
    index: usize,
    audio_cache: &RwSignal<Vec<Option<String>>>,
    prev_audio: &RwSignal<Option<web_sys::HtmlAudioElement>>,
) {
    if let Some(hex) = audio_cache.with(|c| c.get(index).cloned()).flatten() {
        play_hex_audio(&hex, prev_audio);
    }
}

#[component]
fn Tingx() -> impl IntoView {
    let (current, set_current) = signal(0usize);
    let (playing, set_playing) = signal(false);
    let interval_id: RwSignal<Option<i32>> = RwSignal::new(None);
    let prev_audio: RwSignal<Option<web_sys::HtmlAudioElement>> = RwSignal::new(None);
    let audio_cache: RwSignal<Vec<Option<String>>> = RwSignal::new(Vec::new());
    let word_list: RwSignal<Option<Vec<WordCard>>> = RwSignal::new(None);

    {
        let wl = word_list.clone();
        leptos::task::spawn_local(async move {
            wl.set(Some(api::fetch_word_list("").await.unwrap_or_default()));
        });
    }

    let total = move || word_list.get().map(|v| v.len()).unwrap_or(0);

    let prev = move |_| {
        let t = total();
        if t == 0 {
            return;
        }
        set_current.update(|i| *i = if *i == 0 { t - 1 } else { *i - 1 });
    };

    let next = move |_| {
        let t = total();
        if t == 0 {
            return;
        }
        set_current.update(|i| *i = if *i >= t - 1 { 0 } else { *i + 1 });
    };

    let toggle_play = move |_| {
        let new_val = !playing.get_untracked();
        set_playing.set(new_val);
        let win = window().unwrap();
        if new_val {
            play_card_audio(current.get_untracked(), &audio_cache, &prev_audio);
            let cb = Closure::wrap(Box::new({
                let s = set_current;
                let wl = word_list.clone();
                move || {
                    let t = wl.get().map(|v| v.len()).unwrap_or(0);
                    if t == 0 {
                        return;
                    }
                    s.update(|i| *i = if *i >= t - 1 { 0 } else { *i + 1 });
                }
            }) as Box<dyn FnMut()>);
            let id = win
                .set_interval_with_callback_and_timeout_and_arguments_0(
                    cb.as_ref().unchecked_ref(),
                    4000,
                )
                .unwrap();
            cb.forget();
            interval_id.set(Some(id));
        } else {
            if let Some(id) = interval_id.get_untracked() {
                win.clear_interval_with_handle(id);
            }
            interval_id.set(None);
        }
    };

    Effect::new(move |prev: Option<usize>| {
        let idx = current.get();

        if let Some(cards) = word_list.get() {
            let len = cards.len();
            if len == 0 {
                return idx;
            }

            if audio_cache.with(|c| c.is_empty()) {
                audio_cache.set(vec![None; len]);
                let next = if idx + 1 < len { idx + 1 } else { 0 };
                prefetch_audio(idx, &cards[idx].word, &audio_cache, current, &prev_audio, playing);
                if next != idx {
                    prefetch_audio(next, &cards[next].word, &audio_cache, current, &prev_audio, playing);
                }
            }

            if let Some(p) = prev {
                if p != idx {
                    if playing.get() {
                        play_card_audio(idx, &audio_cache, &prev_audio);
                    }
                    let next = if idx + 1 < len { idx + 1 } else { 0 };
                    if audio_cache.with(|c| c.get(next).and_then(|x| x.as_ref()).is_none()) {
                        prefetch_audio(next, &cards[next].word, &audio_cache, current, &prev_audio, playing);
                    }
                }
            }
        }

        idx
    });

    on_cleanup(move || {
        if let Some(id) = interval_id.get_untracked() {
            _ = window().map(|w| w.clear_interval_with_handle(id));
        }
        if let Some(audio) = prev_audio.get_untracked() {
            let _ = audio.pause();
        }
    });

    view! {
        <div class="min-h-screen flex items-center justify-center bg-gradient-to-br from-slate-900 to-slate-800 overflow-x-hidden">
            <div class="flex flex-col items-center gap-8 w-full px-4">
                {move || {
                    match word_list.get() {
                        None => {
                            Either::Left(
                                view! {
                                    <div class="flex items-center justify-center w-full max-w-md mx-auto aspect-[4/3]">
                                        <div class="w-8 h-8 border-2 border-white/20 border-t-white rounded-full animate-spin"></div>
                                    </div>
                                },
                            )
                        }
                        Some(cards) => {
                            Either::Right(
                                view! {
                                    <div class="w-full max-w-md mx-auto" style="clip-path: inset(-999px -48px -999px -48px);">
                                        <div
                                             class="flex transition-transform duration-300 ease-in-out rounded-2xl"
                                             style:transform=move || format!("translateX(calc(-{} * 100%))", current.get())
                                         >
                                             {cards.iter().map(|card| {
                                                 let chars: Vec<char> = card.word.chars().collect();
                                                 view! {
                                                     <div class="flex-[0_0_100%]">
                                                         <div class="mx-6 aspect-[5/7] bg-white/10 backdrop-blur-lg border border-white/20 rounded-2xl shadow-2xl flex flex-col items-center justify-center gap-6 text-white select-none p-6">
                                                            <div class="flex flex-col items-center w-fit mx-auto gap-6">
                                                                <div class="relative w-full text-center py-6">
                                                                    <div class="absolute inset-x-0 top-0 h-full">
                                                                        <div class="absolute inset-x-0 top-[10%] border-t border-white/15"></div>
                                                                        <div class="absolute inset-x-0 top-[37%] border-t border-dashed border-white/25"></div>
                                                                        <div class="absolute inset-x-0 top-[63%] border-t border-white/40"></div>
                                                                        <div class="absolute inset-x-0 top-[90%] border-t border-white/15"></div>
                                                                    </div>
                                                                    <span class="relative text-3xl tracking-wider text-white/90">{card.pinyin.to_string()}</span>
                                                                </div>
                                                                <div class="flex items-center justify-center gap-3 flex-wrap">
                                                                    {chars.iter().map(|ch| {
                                                                        view! {
                                                                            <div class="relative w-24 h-24 border-[3px] border-white/30 flex items-center justify-center text-5xl text-white font-['KaiTi','STKaiti','Kai','楷体',serif]
                                                                                        before:content-[''] before:absolute before:left-0 before:right-0 before:top-1/2 before:border-t before:border-dashed before:border-white/20
                                                                                        after:content-[''] after:absolute after:top-0 after:bottom-0 after:left-1/2 after:border-l after:border-dashed after:border-white/20">
                                                                                {ch.to_string()}
                                                                            </div>
                                                                        }
                                                                    }).collect::<Vec<_>>()}
                                                                </div>
                                                            </div>
                                                        </div>
                                                    </div>
                                                }
                                            }).collect::<Vec<_>>()}
                                        </div>
                                    </div>
                                    <div class="flex items-center gap-6">
                                        <button
                                            on:click=prev
                                            class="w-14 h-14 rounded-full bg-white/10 hover:bg-white/20 border border-white/20 text-white flex items-center justify-center transition-all duration-200 active:scale-90 focus:outline-none focus:ring-2 focus:ring-white/40 disabled:opacity-30"
                                            aria-label="上一页"
                                        >
                                            <svg xmlns="http://www.w3.org/2000/svg" class="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M15 19l-7-7 7-7"/>
                                            </svg>
                                        </button>
                                        <button
                                            on:click=toggle_play
                                            class="w-16 h-16 rounded-full bg-white/20 hover:bg-white/30 border border-white/30 text-white flex items-center justify-center transition-all duration-200 active:scale-90 focus:outline-none focus:ring-2 focus:ring-white/40"
                                            aria-label={move || if playing.get() { "暂停" } else { "播放" }}
                                        >
                                            {move || if playing.get() {
                                                view! {
                                                    <svg xmlns="http://www.w3.org/2000/svg" class="w-7 h-7" viewBox="0 0 24 24" fill="currentColor">
                                                        <path d="M6 19h4V5H6v14zm8-14v14h4V5h-4z"/>
                                                    </svg>
                                                }
                                            } else {
                                                view! {
                                                    <svg xmlns="http://www.w3.org/2000/svg" class="w-7 h-7" viewBox="0 0 24 24" fill="currentColor">
                                                        <path d="M8 5v14l11-7z"/>
                                                    </svg>
                                                }
                                            }}
                                        </button>
                                        <button
                                            on:click=next
                                            class="w-14 h-14 rounded-full bg-white/10 hover:bg-white/20 border border-white/20 text-white flex items-center justify-center transition-all duration-200 active:scale-90 focus:outline-none focus:ring-2 focus:ring-white/40 disabled:opacity-30"
                                            aria-label="下一页"
                                        >
                                            <svg xmlns="http://www.w3.org/2000/svg" class="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M9 5l7 7-7 7"/>
                                            </svg>
                                        </button>
                                    </div>
                                },
                            )
                        }
                    }
                }}
            </div>
        </div>
    }
}
