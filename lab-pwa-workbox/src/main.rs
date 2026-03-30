use leptos::prelude::*;
use gloo_storage::{LocalStorage, Storage};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::{IdbDatabase, IdbOpenDbRequest, IdbTransactionMode};
use wasm_bindgen_futures::{JsFuture, spawn_local};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Todo {
    id: usize,
    task: String,
}

fn request_to_promise(request: IdbOpenDbRequest) -> js_sys::Promise {
    js_sys::Promise::new(&mut |resolve: js_sys::Function, reject: js_sys::Function| {
        let on_success = Closure::once(move |event: web_sys::Event| {
            let target = event.target().expect("event has no target");
            let request = target.dyn_into::<IdbOpenDbRequest>().expect("target is not IdbOpenDbRequest");
            let _ = resolve.call1(&JsValue::NULL, &request.result().unwrap());
        });
        let on_error = Closure::once(move |event: web_sys::Event| {
            let _ = reject.call1(&JsValue::NULL, &event);
        });
        let on_upgrade = Closure::once(move |event: web_sys::IdbVersionChangeEvent| {
            let target = event.target().expect("event has no target");
            let request = target.dyn_into::<IdbOpenDbRequest>().expect("target is not IdbOpenDbRequest");
            let db = request.result().unwrap().dyn_into::<IdbDatabase>().expect("result is not IdbDatabase");
            let _ = db.create_object_store("todos").expect("failed to create object store");
        });

        request.set_onsuccess(Some(on_success.as_ref().unchecked_ref()));
        request.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        request.set_onupgradeneeded(Some(on_upgrade.as_ref().unchecked_ref()));

        on_success.forget();
        on_error.forget();
        on_upgrade.forget();
    })
}

async fn save_todo_db(todo: Todo) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let idb_factory = window.indexed_db()?.ok_or("no indexed_db")?;
    let request = idb_factory.open_with_u32("tangocho_lab", 1)?;
    let result = JsFuture::from(request_to_promise(request)).await?;
    let db: IdbDatabase = result.dyn_into()?;

    let transaction = db.transaction_with_str_and_mode("todos", IdbTransactionMode::Readwrite)?;
    let store = transaction.object_store("todos")?;
    
    let key = JsValue::from(todo.id as u32);
    let value = serde_wasm_bindgen::to_value(&todo)?;
    let _ = store.put_with_key(&value, &key)?;
    
    Ok(())
}

#[component]
fn App() -> impl IntoView {
    // --- LocalStorage: Click count ---
    let (count, set_count) = signal(
        LocalStorage::get::<i32>("click_count").unwrap_or(0)
    );

    Effect::new(move |_| {
        let _ = LocalStorage::set("click_count", count.get());
    });

    // --- LocalStorage: Todo list ---
    // (In a real app, IndexedDB would be better for structured data,
    // but for this experiment, we use LocalStorage to ensure it works in PWA)
    let (todos, set_todos) = signal(
        LocalStorage::get::<Vec<Todo>>("todo_list").unwrap_or_default()
    );
    let (input_text, set_input_text) = signal(String::new());

    Effect::new(move |_| {
        let _ = LocalStorage::set("todo_list", todos.get());
    });

    let add_todo_action = move || {
        let task = input_text.get();
        if task.is_empty() { return; }
        
        let new_todo = Todo {
            id: todos.get().len(),
            task,
        };

        set_todos.update(|list| {
            list.push(new_todo.clone());
        });
        set_input_text.set(String::new());

        // IndexedDBに保存（バックグラウンドで実行）
        spawn_local(async move {
            if let Err(e) = save_todo_db(new_todo).await {
                web_sys::console::error_1(&e);
            } else {
                web_sys::console::log_1(&JsValue::from_str("Saved to IndexedDB"));
            }
        });
    };

    let add_todo_click = move |_| add_todo_action();

    let clear_todos = move |_| {
        set_todos.set(Vec::new());
    };

    view! {
        <main>
            <h1>"Lab: PWA + Storage"</h1>
            <p>"オフライン環境でのデータ永続性を検証しています。"</p>
            
            <section>
                <h2>"1. LocalStorage (Click Count)"</h2>
                <p>"数値を保存します。リロードしても維持されます。"</p>
                <div>
                    <button
                        on:click=move |_| set_count.update(|n| *n += 1)
                    >
                        "Click me: " {count}
                    </button>
                </div>
            </section>

            <hr />

            <section>
                <h2>"2. Storage (Todo with Persistence)"</h2>
                <p>"LocalStorage に加え、ブラウザ標準のデータベース IndexedDB へも保存を試みます。"</p>
                <p>"（LocalStorage は5MB制限がありますが、IndexedDB は大容量データの保存に適しています）"</p>
                <div>
                    <input
                        type="text"
                        prop:value=input_text
                        on:input=move |ev| set_input_text.set(event_target_value(&ev))
                        on:keydown=move |ev| {
                            if ev.key() == "Enter" {
                                add_todo_action();
                            }
                        }
                    />
                    " "
                    <button on:click=add_todo_click>"Add"</button>
                    " "
                    <button on:click=clear_todos>"Clear All"</button>
                </div>
                <ul>
                    <For
                        each=move || todos.get()
                        key=|todo| todo.id
                        children=|todo| view! { <li>{todo.task}</li> }
                    />
                </ul>
            </section>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
