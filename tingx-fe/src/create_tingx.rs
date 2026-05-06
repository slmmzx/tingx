use leptos::either::Either;
use leptos::prelude::*;
use web_sys::window;

#[component]
pub fn CreateTingx() -> impl IntoView {
    let (name, set_name) = signal(String::new());
    let (text, set_text) = signal(String::new());
    let (submitting, set_submitting) = signal(false);
    let (message, set_message) = signal(String::new());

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
        leptos::task::spawn_local(async move {
            match crate::api::create_tingx(&n, &t).await {
                Ok(()) => {
                    set_message.set("创建成功".to_string());
                    set_name.set(String::new());
                    set_text.set(String::new());
                }
                Err(e) => {
                    set_message.set(format!("创建失败: {}", e));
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
        <div class="min-h-screen flex items-center justify-center bg-gradient-to-br from-slate-900 to-slate-800">
            <div class="w-full max-w-md mx-auto p-8 bg-white/10 backdrop-blur-lg rounded-2xl border border-white/20 shadow-2xl">
                <div class="flex items-center justify-between mb-6">
                    <h1 class="text-2xl text-white font-light tracking-wide">"创建 Tingx"</h1>
                    <button
                        on:click=go_home
                        class="text-white/50 hover:text-white/80 transition-colors text-sm"
                    >
                        "返回"
                    </button>
                </div>
                <form on:submit=|ev: leptos::ev::SubmitEvent| ev.prevent_default() class="flex flex-col gap-5">
                    <input
                        type="text"
                        placeholder="名称"
                        prop:value={name.get()}
                        on:input=move |ev| set_name.set(event_target_value(&ev))
                        class="w-full px-4 py-3 rounded-lg bg-white/10 border border-white/20 text-white placeholder-white/40 focus:outline-none focus:ring-2 focus:ring-white/40 transition-all duration-200"
                    />
                    <textarea
                        placeholder="文本"
                        prop:value={text.get()}
                        on:input=move |ev| set_text.set(event_target_value(&ev))
                        class="w-full px-4 py-3 rounded-lg bg-white/10 border border-white/20 text-white placeholder-white/40 focus:outline-none focus:ring-2 focus:ring-white/40 transition-all duration-200 min-h-[160px] resize-none"
                    ></textarea>
                    <div class="flex gap-4">
                        <button
                            type="submit"
                            on:click=submit
                            disabled=move || submitting.get()
                            class="flex-1 px-4 py-3 rounded-lg bg-white/20 hover:bg-white/30 border border-white/20 text-white transition-all duration-200 active:scale-[0.98] disabled:opacity-50 disabled:cursor-not-allowed"
                        >
                            {move || if submitting.get() { "提交中..." } else { "提交" }}
                        </button>
                        <button
                            type="button"
                            on:click=reset
                            class="flex-1 px-4 py-3 rounded-lg bg-white/10 hover:bg-white/20 border border-white/20 text-white transition-all duration-200 active:scale-[0.98]"
                        >
                            "重置"
                        </button>
                    </div>
                    {move || {
                        let msg = message.get();
                        if msg.is_empty() {
                            return Either::Left(view! { <span></span> });
                        }
                        let is_success = msg == "创建成功";
                        Either::Right(
                            view! {
                                <p class=format!("text-center {}", if is_success { "text-green-300" } else { "text-red-300" })>
                                    {msg}
                                </p>
                            },
                        )
                    }}
                </form>
            </div>
        </div>
    }
}
