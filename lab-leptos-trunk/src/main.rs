use leptos::prelude::*;

#[component]
fn App() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <main>
            <h1>"Lab: Leptos 0.7 + Trunk"</h1>
            <p>"Leptos 0.7 CSR (Client Side Rendering) の検証環境です。"</p>
            <button
                on:click=move |_| set_count.update(|n| *n += 1)
            >
                "Click me: " {count}
            </button>
            <p>
                "ビルド検証: trunk build --release を実行して dist/ 以下のファイルサイズを確認してください。"
            </p>
        </main>
    }
}

fn main() {
    // パニック時にブラウザコンソールにエラーを表示
    console_error_panic_hook::set_once();
    
    mount_to_body(App);
}
