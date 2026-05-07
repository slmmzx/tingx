use leptos::either::Either;
use leptos::prelude::*;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::window;

use crate::api::GetTingx;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = ocrImage)]
    async fn ocr_image(base64: &str) -> JsValue;
}

#[component]
pub fn CreateTingx() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (text, set_text) = signal(String::new());
    let (submitting, set_submitting) = signal(false);
    let (ocr_loading, set_ocr_loading) = signal(false);
    let (message, set_message) = signal(String::new());
    let success_msg: RwSignal<Option<String>> = RwSignal::new(None);
    let share_url: RwSignal<Option<String>> = RwSignal::new(None);
    let tingx_list: RwSignal<Option<Vec<GetTingx>>> = RwSignal::new(None);
    let ocr_onload = std::rc::Rc::new(std::cell::RefCell::new(None::<Closure<dyn FnMut()>>));

    {
        let tl = tingx_list.clone();
        leptos::task::spawn_local(async move {
            match crate::api::fetch_tingx_list().await {
                Ok(data) => tl.set(Some(data)),
                Err(e) => {
                    if let Some(error) = use_context::<RwSignal<Option<String>>>() {
                        error.set(Some(e));
                    }
                    tl.set(Some(Vec::new()));
                }
            }
        });
    }

    let refresh_list = {
        let tl = tingx_list.clone();
        move || {
            let tl2 = tl.clone();
            leptos::task::spawn_local(async move {
                match crate::api::fetch_tingx_list().await {
                    Ok(data) => tl2.set(Some(data)),
                    Err(_) => {}
                }
            });
        }
    };

    let reset = move |_| {
        set_name.set(String::new());
        set_text.set(String::new());
        set_message.set(String::new());
    };

    let submit = move |_| {
        if submitting.get_untracked() {
            return;
        }
        set_submitting.set(true);
        set_message.set(String::new());
        let n = name.get_untracked();
        let t = text.get_untracked();
        if n.is_empty() || t.is_empty() {
            set_message.set("名称和文本不能为空".to_string());
            set_submitting.set(false);
            return;
        }
        let rf = refresh_list.clone();
        leptos::task::spawn_local(async move {
            match crate::api::create_tingx(&n, &t).await {
                Ok(()) => {
                    set_name.set(String::new());
                    set_text.set(String::new());
                    success_msg.set(Some("创建成功".to_string()));
                    let sm = success_msg.clone();
                    leptos::task::spawn_local(async move {
                        let promise = js_sys::Promise::new(&mut |resolve, _| {
                            let _ = web_sys::window().and_then(|w| {
                                w.set_timeout_with_callback_and_timeout_and_arguments_0(
                                    &resolve, 1500,
                                ).ok()
                            });
                        });
                        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
                        sm.set(None);
                    });
                    rf();
                }
                Err(e) => {
                    if let Some(error) = use_context::<RwSignal<Option<String>>>() {
                        error.set(Some(e));
                    }
                }
            }
            set_submitting.set(false);
        });
    };

    let go_home = move |_| {
        if let Some(win) = window() {
            let _ = win.location().set_href("/");
        }
    };

    view! {
        <style>{"@keyframes slideUp{from{opacity:0;transform:translateY(12px)}to{opacity:1;transform:translateY(0)}}@keyframes scaleFadeIn{from{opacity:0;transform:scale(0.95)}to{opacity:1;transform:scale(1)}}"}</style>
        <div class="min-h-screen overflow-y-auto bg-gradient-to-br from-stone-50 to-white">
            <div class="max-w-6xl mx-auto px-6 py-12">
                <div class="flex items-center justify-between mb-10">
                    <h1 class="text-3xl text-slate-800 font-['Noto_Serif_SC','STSong',serif] tracking-wider">"创建 Tingx"</h1>
                    <button
                        on:click=go_home
                        class="px-4 py-2 text-blue-600/60 hover:text-blue-600 border border-blue-200/60 hover:border-blue-300 rounded-md transition-all duration-300 text-sm tracking-wide"
                    >
                        "← 返回"
                    </button>
                </div>

                <div class="rounded-xl bg-white border border-blue-100/60 shadow-sm p-8 mb-12 relative">
                    <div class="absolute top-0 left-8 right-8 h-px bg-gradient-to-r from-transparent via-blue-300/60 to-transparent"></div>
                    <form on:submit=|ev: leptos::ev::SubmitEvent| ev.prevent_default() class="flex flex-col gap-6">
                        <div>
                            <label class="block text-slate-500 text-xs tracking-[0.2em] uppercase mb-3 font-light">"名称"</label>
                            <input
                                type="text"
                                placeholder="例如：第一课"
                                prop:value={name.get()}
                                on:input=move |ev| set_name.set(event_target_value(&ev))
                                class="w-full bg-transparent border-b border-blue-200/60 pb-3 text-slate-800 text-lg placeholder-slate-400 focus:outline-none focus:border-blue-400 transition-colors duration-300 font-['Noto_Serif_SC','STSong',serif]"
                            />
                        </div>
                        <div>
                            <label class="block text-slate-500 text-xs tracking-[0.2em] uppercase mb-3 font-light">"文本"</label>
                            <textarea
                                placeholder="输入中文文本..."
                                on:input=move |ev| set_text.set(event_target_value(&ev))
                                class="w-full bg-transparent border-b border-blue-200/60 pb-3 text-slate-800 text-base placeholder-slate-400 focus:outline-none focus:border-blue-400 transition-colors duration-300 min-h-[120px] resize-none leading-relaxed font-['Noto_Serif_SC','STSong',serif]"
                            >{move || text.get()}</textarea>
                        </div>
                        <div class="flex items-center gap-3">
                            <button
                                type="button"
                                 on:click=move |_| {
                                        let el = web_sys::window()
                                            .and_then(|w| w.document())
                                            .and_then(|d| d.query_selector(".ocr-input").ok())
                                            .flatten()
                                            .map(|el| el.unchecked_into::<web_sys::HtmlInputElement>());
                                        if let Some(input) = el {
                                            input.click();
                                        }
                                    }
                                disabled=move || ocr_loading.get()
                                class="px-4 py-2 rounded-md bg-slate-50 hover:bg-slate-100 border border-slate-200 text-slate-500 hover:text-slate-600 text-sm transition-all duration-200 disabled:opacity-40 disabled:cursor-not-allowed tracking-wide"
                            >
                                {move || if ocr_loading.get() { "识别中..." } else { "📷 OCR" }}
                            </button>
                            <input type="file" accept="image/*"
                                   class="ocr-input hidden"
                                   style="display:none"
                                   on:change=move |ev| {
                                        if let Some(target) = ev.target() {
                                            let inp = target.unchecked_into::<web_sys::HtmlInputElement>();
                                            if let Some(files) = inp.files() {
                                                if let Some(file) = files.item(0) {
                                                     set_ocr_loading.set(true);
                                                     let set_ld = set_ocr_loading;
                                                    let reset_inp = inp.clone();
                                                    let stored = ocr_onload.clone();
                                                    *stored.borrow_mut() = None;
                                                    let reader = web_sys::FileReader::new().unwrap();
                                                    let r = reader.clone();
                                                    let cb = Closure::wrap(Box::new(move || {
                                                         if let Ok(v) = r.result() {
                                                             if let Some(url) = v.as_string() {
                                                                 leptos::task::spawn_local(async move {
                                                                     let out = ocr_image(&url).await;
                                                                     if let Some(txt) = out.as_string() {
                                                                         if !txt.is_empty() {
                                                                             if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                                                                                 if let Ok(Some(el)) = doc.query_selector("textarea") {
                                                                                     let ta = el.unchecked_into::<web_sys::HtmlTextAreaElement>();
                                                                                     let cur = ta.value();
                                                                                     if cur.is_empty() {
                                                                                         ta.set_value(&txt);
                                                                                     } else {
                                                                                         ta.set_value(&format!("{}\n{}", cur, txt));
                                                                                     }
                                                                                 }
                                                                             }
                                                                         }
                                                                     }
                                                                     set_ld.set(false);
                                                                 });
                                                             }
                                                         }
                                                         let _ = reset_inp.set_value("");
                                                     }) as Box<dyn FnMut()>);
                                                    reader.set_onload(Some(cb.as_ref().unchecked_ref()));
                                                    *stored.borrow_mut() = Some(cb);
                                                    let _ = reader.read_as_data_url(file.unchecked_ref::<web_sys::Blob>());
                                                }
                                            }
                                        }
                                   }
                             />
                        </div>
                        <div class="flex gap-4 pt-2">
                            <button
                                type="submit"
                                on:click=submit
                                disabled=move || submitting.get()
                                class="flex-1 px-6 py-3 rounded-md bg-blue-50 hover:bg-blue-100 border border-blue-200/60 hover:border-blue-300 text-blue-600 transition-all duration-300 active:scale-[0.98] disabled:opacity-40 disabled:cursor-not-allowed tracking-wider"
                            >
                                {move || if submitting.get() { "提交中..." } else { "提交" }}
                            </button>
                            <button
                                type="button"
                                on:click=reset
                                class="flex-1 px-6 py-3 rounded-md bg-slate-50 hover:bg-slate-100 border border-slate-200 hover:border-slate-300 text-slate-600 transition-all duration-300 active:scale-[0.98] tracking-wider"
                            >
                                "重置"
                            </button>
                        </div>
                        {move || {
                            let msg = message.get();
                            if msg.is_empty() {
                                return Either::Left(view! { <span></span> });
                            }
                            Either::Right(
                                view! {
                                    <p class="text-center text-sm tracking-wide text-red-400">
                                        {msg}
                                    </p>
                                },
                            )
                        }}
                    </form>
                    <div class="absolute bottom-0 left-8 right-8 h-px bg-gradient-to-r from-transparent via-blue-300/40 to-transparent"></div>
                </div>

                {move || success_msg.get().map(|msg| {
                    view! {
                        <div class="fixed inset-0 z-[100] flex items-center justify-center bg-black/50 backdrop-blur-sm"
                             on:click=move |_| success_msg.set(None)>
                            <div class="bg-white border border-emerald-200 rounded-xl p-6 max-w-sm mx-4 shadow-lg"
                                 on:click=|ev| ev.stop_propagation()>
                                <div class="text-center">
                                    <div class="w-12 h-12 mx-auto mb-3 rounded-full bg-emerald-100 flex items-center justify-center">
                                        <svg class="w-6 h-6 text-emerald-500" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                            <path stroke-linecap="round" stroke-linejoin="round" d="M5 13l4 4L19 7"/>
                                        </svg>
                                    </div>
                                    <p class="text-emerald-700 text-base">{msg}</p>
                                </div>
                            </div>
                        </div>
                    }
                })}

                {move || share_url.get().map(|url| {
                    let u_copy = url.clone();
                    let u_open = url.clone();
                    view! {
                        <div class="fixed inset-0 z-[100] flex items-center justify-center bg-black/50 backdrop-blur-sm"
                             on:click=move |_| share_url.set(None)>
                            <div class="relative w-[420px] max-w-[calc(100vw-2rem)] bg-white rounded-2xl shadow-lg border border-slate-200 overflow-hidden"
                                 style="animation:scaleFadeIn 0.25s ease-out"
                                 on:click=|ev| ev.stop_propagation()>
                                <div class="absolute top-0 left-0 right-0 h-px bg-gradient-to-r from-transparent via-blue-300 to-transparent"></div>
                                <div class="p-6">
                                    <div class="flex items-center justify-between mb-5">
                                        <div class="flex items-center gap-3">
                                            <div class="w-8 h-8 rounded-lg bg-blue-50 flex items-center justify-center">
                                                <svg class="w-4 h-4 text-blue-500" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
                                                    <path stroke-linecap="round" stroke-linejoin="round" d="M4 12v8a2 2 0 002 2h12a2 2 0 002-2v-8M16 6l-4-4-4 4M12 2v13"/>
                                                </svg>
                                            </div>
                                            <span class="text-slate-700 text-sm tracking-wide">"分享链接"</span>
                                        </div>
                                        <button on:click=move |_| share_url.set(None)
                                                class="w-7 h-7 rounded-full flex items-center justify-center text-slate-400 hover:text-slate-600 hover:bg-slate-100 transition-all duration-200">
                                            <svg class="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12"/>
                                            </svg>
                                        </button>
                                    </div>
                                    <div class="flex items-center gap-2.5">
                                        <div class="flex-1 relative">
                                            <input type="text" readonly value={url}
                                                   class="w-full px-3.5 py-3 rounded-xl bg-slate-50 border border-slate-200 text-slate-500 text-xs font-mono focus:outline-none cursor-default tracking-wide"
                                                   style="caret-color:transparent"
                                                   on:focus=|ev| {
                                                       if let Some(target) = ev.target() {
                                                           let input = target.unchecked_into::<web_sys::HtmlInputElement>();
                                                           let _ = input.select();
                                                       }
                                                   }
                                            />
                                        </div>
                                        <button
                                            on:click=move |_| {
                                                if let Some(win) = window() {
                                                    let _ = win.navigator().clipboard().write_text(&u_copy);
                                                }
                                            }
                                            class="w-10 h-10 rounded-xl flex items-center justify-center shrink-0 transition-all duration-200 active:scale-90 hover:bg-blue-50"
                                            style:color="var(--text-muted)"
                                            title="复制"
                                        >
                                            <svg class="w-4 h-4 text-slate-500" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z"/>
                                            </svg>
                                        </button>
                                        <button
                                            on:click=move |_| {
                                                if let Some(win) = window() {
                                                    let _ = win.open_with_url(&u_open);
                                                }
                                            }
                                            class="w-10 h-10 rounded-xl flex items-center justify-center shrink-0 transition-all duration-200 active:scale-90 hover:bg-blue-50"
                                            style:color="var(--text-muted)"
                                            title="在新页面打开"
                                        >
                                            <svg class="w-4 h-4 text-slate-500" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
                                                <path stroke-linecap="round" stroke-linejoin="round" d="M3.75 3.75v4.5m0-4.5h4.5m-4.5 0L9 9M3.75 20.25v-4.5m0 4.5h4.5m-4.5 0L9 15M20.25 3.75h-4.5m4.5 0v4.5m0-4.5L15 9m5.25 11.25h-4.5m4.5 0v-4.5m0 4.5L15 15"/>
                                            </svg>
                                        </button>
                                    </div>
                                </div>
                                <div class="absolute bottom-0 left-0 right-0 h-px bg-gradient-to-r from-transparent via-blue-300/40 to-transparent"></div>
                            </div>
                        </div>
                    }
                })}

                <div class="flex items-center gap-4 mb-8">
                    <div class="h-px flex-1 bg-gradient-to-r from-blue-200 to-transparent"></div>
                    <span class="text-slate-400 text-xs tracking-[0.3em] uppercase font-light">"已提交"</span>
                    <div class="h-px flex-1 bg-gradient-to-l from-blue-200 to-transparent"></div>
                </div>

                {move || match tingx_list.get() {
                    None => {
                        Either::Left(
                            view! {
                                <div class="flex justify-center py-16">
                                    <div class="w-6 h-6 border-2 border-blue-200 border-t-blue-400 rounded-full animate-spin"></div>
                                </div>
                            },
                        )
                    }
                    Some(list) => {
                        Either::Right(
                            view! {
                                <div class="flex flex-wrap -mx-2">
                                    {list.iter().enumerate().map(|(i, item)| {
                                        view! {
                                            <div class="w-64 flex-shrink-0 px-2 mb-4">
                                                <div
                                                    class="group rounded-lg bg-white border border-slate-200 hover:border-blue-300 transition-all duration-500 relative overflow-hidden h-full shadow-sm"
                                                    style=format!("animation: slideUp 0.4s ease-out forwards; animation-delay: {}ms", i * 60)
                                                >
                                                    <div class="absolute left-0 top-0 bottom-0 w-0.5 bg-gradient-to-b from-blue-400/60 via-blue-300/30 to-transparent"></div>
                                                    <button
                                                        on:click={
                                                            let id = item.id.clone();
                                                            move |_| {
                                                                let origin = window().and_then(|w| w.location().origin().ok()).unwrap_or_default();
                                                                share_url.set(Some(format!("{}/tingx?id={}", origin, id)));
                                                            }
                                                        }
                                                         class="absolute top-2 right-2 left-auto z-10 w-6 h-6 rounded flex items-center justify-center transition-opacity duration-200"
                                                        style:background="rgba(59,130,246,0.08)"
                                                        style:color="var(--text-muted)"
                                                        aria-label="分享"
                                                    >
                                                        <svg class="w-3.5 h-3.5 text-slate-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
                                                            <path stroke-linecap="round" stroke-linejoin="round" d="M4 12v8a2 2 0 002 2h12a2 2 0 002-2v-8M16 6l-4-4-4 4M12 2v13"/>
                                                        </svg>
                                                    </button>
                                                    <div class="p-4 pl-6">
                                                        <h3 class="truncate text-slate-800 font-['Noto_Serif_SC','STSong',serif] text-sm mb-2 tracking-wide">{item.name.to_string()}</h3>
                                                        <div class="flex flex-wrap gap-1.5">
                                                            {item.words.iter().map(|w| {
                                                                view! {
                                                                    <span class="inline-flex px-2 py-1 rounded text-xs"
                                                                          style:background="rgba(59,130,246,0.06)"
                                                                          style:border="1px solid rgba(59,130,246,0.15)"
                                                                          style:color="var(--text-muted)"
                                                                    >
                                                                        <span class="text-slate-600 font-['Noto_Serif_SC','STSong',serif]">{w.word.to_string()}</span>
                                                                    </span>
                                                                }
                                                            }).collect::<Vec<_>>()}
                                                        </div>
                                                    </div>
                                                    <div class="absolute inset-0 bg-gradient-to-r from-blue-500/0 via-blue-500/0 to-blue-100/5 opacity-0 group-hover:opacity-100 transition-opacity duration-500 pointer-events-none"></div>
                                                </div>
                                            </div>
                                        }
                                    }).collect::<Vec<_>>()}
                                </div>
                                {move || {
                                    let l = tingx_list.get();
                                    match l {
                                        Some(ref items) if items.is_empty() => {
                                            Either::Left(
                                                view! {
                                                    <div class="text-center py-16">
                                                        <p class="text-slate-400 text-sm tracking-wider font-light">"暂无提交"</p>
                                                    </div>
                                                },
                                            )
                                        }
                                        _ => Either::Right(view! { <span></span> }),
                                    }
                                }}
                            },
                        )
                    }
                }}
            </div>
        </div>
    }
}
