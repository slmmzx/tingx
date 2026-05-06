use leptos::either::Either;
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use leptos_router::components::*;
use leptos_router::hooks::use_location;
use leptos_router::path;
use wasm_bindgen::prelude::*;
use web_sys::window;

use api::WordCard;
use error::ErrorModal;

mod api;
mod create_tingx;
mod error;

fn main() {
    mount_to_body(|| {
        let global_error: RwSignal<Option<String>> = RwSignal::new(None);
        provide_context(global_error);

        view! {
            <Router>
                <Routes fallback=|| view! { <div>"Not Found"</div> }>
                    <Route path=path!("tingx") view=Tingx />
                    <Route path=path!("create-tingx") view=create_tingx::CreateTingx />
                </Routes>
            </Router>
            <ErrorModal />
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
    let location = use_location();

    let light_mode: RwSignal<bool> = RwSignal::new(true);
    let show_settings: RwSignal<bool> = RwSignal::new(false);

    {
        let wl = word_list.clone();
        let query = use_context::<RwSignal<Option<String>>>().unwrap();
        let id = location.query.get_untracked().get("id").unwrap_or_default();
        leptos::task::spawn_local(async move {
            if id.is_empty() {
                query.set(Some("缺少 id 参数".to_string()));
                wl.set(Some(Vec::new()));
                return;
            }
            match api::fetch_word_list(&id).await {
                Ok(data) => wl.set(Some(data)),
                Err(e) => {
                    wl.set(Some(Vec::new()));
                    query.set(Some(e));
                }
            }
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
                let cur = current;
                let sp = set_playing;
                let ii = interval_id;
                let wl = word_list.clone();
                move || {
                    let t = wl.get().map(|v| v.len()).unwrap_or(0);
                    if t == 0 {
                        return;
                    }
                    let c = cur.get_untracked();
                    if c >= t - 1 {
                        s.set(0);
                        if let Some(id) = ii.get_untracked() {
                            let _ = window().map(|w| w.clear_interval_with_handle(id));
                        }
                        ii.set(None);
                        sp.set(false);
                    } else {
                        s.set(c + 1);
                    }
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
        <style>{"[data-theme=light]{--bg1:#f8fafc;--bg2:#e2e8f0;--text:#1e293b;--text-muted:#64748b;--card-bg:rgba(255,255,255,0.92);--card-border:rgba(0,0,0,0.1);--btn-bg:rgba(0,0,0,0.05);--btn-hover:rgba(0,0,0,0.1);--btn-border:rgba(0,0,0,0.15);--l1:rgba(0,0,0,0.1);--l2:rgba(0,0,0,0.2);--l3:rgba(0,0,0,0.35);--l4:rgba(0,0,0,0.12);--tian-b:rgba(0,0,0,0.25);--tian-d:rgba(0,0,0,0.12);--prog:rgba(0,0,0,0.45);--spin:rgba(0,0,0,0.2);--spin-t:rgba(0,0,0,0.8);--popup-bg:rgba(255,255,255,0.95);--set-btn:rgba(0,0,0,0.04);--set-icon:rgba(0,0,0,0.45);--popup-border:rgba(0,0,0,0.1);--opt-bg:rgba(0,0,0,0.04);--opt-text:#1e293b;--dot-border:rgba(0,0,0,0.35);--dot-bg:#f8fafc;--opt-dark-bg:transparent;--opt-dark-text:#1e293b;--dot-dark-border:rgba(0,0,0,0.35);--dot-dark-bg:transparent}[data-theme=dark]{--bg1:#0f172a;--bg2:#1e293b;--text:#f8fafc;--text-muted:#94a3b8;--card-bg:rgba(255,255,255,0.08);--card-border:rgba(255,255,255,0.2);--btn-bg:rgba(255,255,255,0.08);--btn-hover:rgba(255,255,255,0.15);--btn-border:rgba(255,255,255,0.2);--l1:rgba(255,255,255,0.12);--l2:rgba(255,255,255,0.22);--l3:rgba(255,255,255,0.38);--l4:rgba(255,255,255,0.15);--tian-b:rgba(255,255,255,0.28);--tian-d:rgba(255,255,255,0.18);--prog:rgba(255,255,255,0.45);--spin:rgba(255,255,255,0.2);--spin-t:rgba(255,255,255,0.8);--popup-bg:rgba(30,41,59,0.95);--set-btn:rgba(255,255,255,0.06);--set-icon:rgba(255,255,255,0.45);--popup-border:rgba(255,255,255,0.15);--opt-bg:rgba(255,255,255,0.08);--opt-text:#f8fafc;--dot-border:rgba(255,255,255,0.4);--dot-bg:transparent;--opt-dark-bg:rgba(255,255,255,0.08);--opt-dark-text:#f8fafc;--dot-dark-border:rgba(255,255,255,0.4);--dot-dark-bg:#0f172a}.tian-cell{position:relative;display:flex;align-items:center;justify-content:center;border:3px solid var(--tian-b);color:var(--text);width:6rem;height:6rem;font-size:3rem;line-height:1}.tian-cell::before{content:'';position:absolute;left:0;right:0;top:50%;border-top:1px dashed var(--tian-d)}.tian-cell::after{content:'';position:absolute;top:0;bottom:0;left:50%;border-left:1px dashed var(--tian-d)}"}</style>
        <div
            class="min-h-screen flex items-center justify-center overflow-x-hidden"
            data-theme=move || if light_mode.get() { "light" } else { "dark" }
            style:background=move || if light_mode.get() { "linear-gradient(135deg,#f8fafc,#e2e8f0)" } else { "linear-gradient(135deg,#0f172a,#1e293b)" }
        >
            <div class="flex flex-col items-center gap-8 w-full px-4 relative">
                <div class="absolute top-0 right-0 z-20">
                    <button
                        on:click=move |_| show_settings.update(|s| *s = !*s)
                        class="w-9 h-9 rounded-full flex items-center justify-center"
                        style:border-style="none"
                        style:background="var(--set-btn)"
                        style:color="var(--set-icon)"
                        aria-label="设置"
                    >
                        <svg xmlns="http://www.w3.org/2000/svg" class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
                            <path stroke-linecap="round" stroke-linejoin="round" d="M9.594 3.94c.09-.542.56-.94 1.11-.94h2.593c.55 0 1.02.398 1.11.94l.213 1.281c.063.374.313.686.645.87.074.04.147.083.22.127.324.196.72.257 1.075.124l1.217-.456a1.125 1.125 0 011.37.49l1.296 2.247a1.125 1.125 0 01-.26 1.431l-1.003.827c-.293.24-.438.613-.431.992a6.759 6.759 0 010 .255c-.007.378.138.75.43.99l1.005.828c.424.35.534.954.26 1.43l-1.298 2.247a1.125 1.125 0 01-1.369.491l-1.217-.456c-.355-.133-.75-.072-1.076.124a6.57 6.57 0 01-.22.128c-.331.183-.581.495-.644.869l-.213 1.28c-.09.543-.56.941-1.11.941h-2.594c-.55 0-1.02-.398-1.11-.94l-.213-1.281c-.062-.374-.312-.686-.644-.87a6.52 6.52 0 01-.22-.127c-.325-.196-.72-.257-1.076-.124l-1.217.456a1.125 1.125 0 01-1.369-.49l-1.297-2.247a1.125 1.125 0 01.26-1.431l1.004-.827c.292-.24.437-.613.43-.992a6.932 6.932 0 010-.255c.007-.378-.138-.75-.43-.99l-1.004-.828a1.125 1.125 0 01-.26-1.43l1.297-2.247a1.125 1.125 0 011.37-.491l1.216.456c.356.133.751.072 1.076-.124.072-.044.146-.087.22-.128.332-.183.582-.495.644-.869l.214-1.281z"/>
                            <path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"/>
                        </svg>
                    </button>
                    {move || show_settings.get().then(|| {
                        view! {
                            <>
                                <div class="fixed inset-0 z-20" on:click=move |_| show_settings.set(false)></div>
                                <div class="absolute right-0 top-[calc(100%+6px)] min-w-[120px] rounded-lg shadow-lg border overflow-hidden z-30"
                                     style:background="var(--popup-bg)"
                                     style:border-color="var(--popup-border)"
                                >
                                    <button
                                        on:click=move |_| { light_mode.set(true); show_settings.set(false); }
                                        class="w-full px-4 py-2.5 text-sm text-left flex items-center gap-3 transition-colors duration-150"
                                        style:color="var(--opt-text)"
                                        style:background="var(--opt-bg)"
                                    >
                                        <span class="w-3.5 h-3.5 rounded-full border-2 flex-shrink-0"
                                              style:border-color="var(--dot-border)"
                                              style:background="var(--dot-bg)"
                                        ></span>
                                        "白色"
                                    </button>
                                    <button
                                        on:click=move |_| { light_mode.set(false); show_settings.set(false); }
                                        class="w-full px-4 py-2.5 text-sm text-left flex items-center gap-3 transition-colors duration-150"
                                        style:color="var(--opt-dark-text)"
                                        style:background="var(--opt-dark-bg)"
                                    >
                                        <span class="w-3.5 h-3.5 rounded-full border-2 flex-shrink-0"
                                              style:border-color="var(--dot-dark-border)"
                                              style:background="var(--dot-dark-bg)"
                                        ></span>
                                        "暗色"
                                    </button>
                                </div>
                            </>
                        }
                    })}
                </div>

                {move || {
                    match word_list.get() {
                        None => {
                            Either::Left(
                                view! {
                                    <div class="flex items-center justify-center w-full max-w-md mx-auto aspect-[4/3]">
                                        <div class="w-8 h-8 border-2 rounded-full animate-spin"
                                             style:border-color="var(--spin)"
                                             style:border-top-color="var(--spin-t)"
                                        ></div>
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
                                                         <div class="mx-6 aspect-[5/7] backdrop-blur-lg rounded-2xl shadow-2xl flex flex-col items-center justify-center gap-6 select-none p-6"
                                                              style:background="var(--card-bg)"
                                                              style:border="1px solid var(--card-border)"
                                                              style:color="var(--text)"
                                                         >
                                                            <div class="flex flex-col items-center w-fit mx-auto gap-6">
                                                                <div class="relative w-full text-center py-6">
                                                                    <div class="absolute inset-x-0 top-0 h-full">
                                                                        <div class="absolute inset-x-0 top-[10%] border-t" style="border-color:var(--l1)"></div>
                                                                        <div class="absolute inset-x-0 top-[37%] border-t border-dashed" style="border-color:var(--l2)"></div>
                                                                        <div class="absolute inset-x-0 top-[63%] border-t" style="border-color:var(--l3)"></div>
                                                                        <div class="absolute inset-x-0 top-[90%] border-t" style="border-color:var(--l4)"></div>
                                                                    </div>
                                                                    <span class="relative text-3xl tracking-wider" style:color="var(--text-muted)">{card.pinyin.to_string()}</span>
                                                                </div>
                                                                <div class="flex items-center justify-center gap-3 flex-wrap">
                                                                    {chars.iter().map(|ch| {
                                                                        view! { <div class="tian-cell">{ch.to_string()}</div> }
                                                                    }).collect::<Vec<_>>()}
                                                                </div>
                                                            </div>
                                                        </div>
                                                     </div>
                                                 }
                                             }).collect::<Vec<_>>()}
                                         </div>
                                     </div>
                                     <div style:color="var(--prog)" style:letter-spacing="0.15em" class="text-xs font-light">
                                         {move || format!("{} / {}", current.get() + 1, cards.len())}
                                     </div>
                                     <div class="flex items-center gap-6">
                                         <button
                                             on:click=prev
                                             class="w-14 h-14 rounded-full flex items-center justify-center transition-all duration-200 active:scale-90 focus:outline-none focus:ring-2 disabled:opacity-30"
                                             style:background="var(--btn-bg)"
                                             style:border="1px solid var(--btn-border)"
                                             style:color="var(--text-muted)"
                                             aria-label="上一页"
                                         >
                                             <svg xmlns="http://www.w3.org/2000/svg" class="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                                 <path stroke-linecap="round" stroke-linejoin="round" d="M15 19l-7-7 7-7"/>
                                             </svg>
                                         </button>
                                         <button
                                             on:click=toggle_play
                                             class="w-16 h-16 rounded-full flex items-center justify-center transition-all duration-200 active:scale-90 focus:outline-none focus:ring-2"
                                             style:background="var(--btn-bg)"
                                             style:border="1px solid var(--btn-border)"
                                             style:color="var(--text-muted)"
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
                                             class="w-14 h-14 rounded-full flex items-center justify-center transition-all duration-200 active:scale-90 focus:outline-none focus:ring-2 disabled:opacity-30"
                                             style:background="var(--btn-bg)"
                                             style:border="1px solid var(--btn-border)"
                                             style:color="var(--text-muted)"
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
