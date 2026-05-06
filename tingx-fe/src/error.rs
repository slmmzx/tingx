use leptos::prelude::*;

#[component]
pub fn ErrorModal() -> impl IntoView {
    let error = use_context::<RwSignal<Option<String>>>().expect("error signal not provided");

    view! {
        {move || error.get().map(|msg| {
            view! {
                <div
                    class="fixed inset-0 z-[100] flex items-center justify-center bg-black/60 backdrop-blur-sm"
                    on:click=move |_| error.set(None)
                >
                    <div
                        class="bg-slate-800 border border-red-500/30 rounded-xl p-6 max-w-md mx-4 shadow-2xl"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <p class="text-red-200 text-sm leading-relaxed">{msg}</p>
                        <button
                            on:click=move |_| error.set(None)
                            class="mt-5 w-full px-4 py-2.5 rounded-lg bg-red-500/15 hover:bg-red-500/25 border border-red-500/25 hover:border-red-500/40 text-red-300 text-sm transition-all duration-200 tracking-wide"
                        >
                            "关闭"
                        </button>
                    </div>
                </div>
            }
        })}
    }
}
