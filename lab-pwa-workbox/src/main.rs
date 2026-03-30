use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <main>
            <h1>"Lab: PWA + Workbox"</h1>
            <p>"Workbox を使用した PWA (Service Worker) の検証環境です。"</p>
            <button
                on:click=move |_| set_count.update(|n| *n += 1)
            >
                "Click me: " {count}
            </button>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
