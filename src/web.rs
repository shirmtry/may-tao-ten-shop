use crate::{CATEGORIES, dom::*, favorite, names};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static SAVED: RefCell<Vec<String>> = RefCell::new(load("favs",Vec::new()));
}

fn generate() {
    let suggestions = names(&value("cat"), &value("style"), js_sys::Math::random);
    let rows:String=suggestions.iter().map(|s| {
        let name=escape(s);
        format!(r#"<div class="list-item" style="padding:6px"><button class="name-chip" data-name="{name}">{name}</button>
            <button class="btn sm" data-fav="{name}" title="Lưu tên" aria-label="Lưu tên">⭐</button></div>"#)
    }).collect();
    html("results", rows);
}

fn render_saved() {
    SAVED.with_borrow(|saved| {
        if saved.is_empty() {
            html("favs",r#"<div class="empty">Chưa lưu tên nào. Bấm ⭐ ở một gợi ý bạn thích nhé!</div>"#);
            return;
        }
        let rows:String=saved.iter().map(|s| {
            let name=escape(s);
            format!(r#"<div class="list-item"><span>⭐ {name}</span><button class="btn sm danger" aria-label="Bỏ lưu" data-unfav="{name}">✕</button></div>"#)
        }).collect();
        html("favs",rows);
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    let options: String = CATEGORIES
        .iter()
        .map(|(category, _)| format!("<option>{category}</option>"))
        .collect();
    html("cat", options);
    on("btn-gen", "click", |_| generate());
    on("results", "click", |event| {
        if let Some(name) = data(&event, "name") {
            copy(name);
        }
        if let Some(name) = data(&event, "fav") {
            let added = SAVED.with_borrow_mut(|saved| {
                if !favorite(saved, name.clone()) {
                    return false;
                }
                save("favs", saved);
                true
            });
            if added {
                render_saved();
                toast(format!("Đã lưu: {name}"));
            } else {
                toast("Tên này đã có trong danh sách lưu");
            }
        }
    });
    on("favs", "click", |event| {
        if let Some(name) = data(&event, "unfav") {
            SAVED.with_borrow_mut(|saved| {
                saved.retain(|s| s != &name);
                save("favs", saved);
            });
            render_saved();
        }
    });
    render_saved();
    generate();
}
