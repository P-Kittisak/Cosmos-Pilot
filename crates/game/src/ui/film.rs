//! คลิปแนะนำเกม เล่นเองครั้งแรกที่เปิดเกมในเบราว์เซอร์นี้ และเปิดดูซ้ำได้จากหน้าแรกหรือตั้งค่า

use super::icon::Icon;
use super::state;
use crate::{engine, store};
use leptos::html::{Button, Video};
use leptos::prelude::*;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, PartialEq)]
enum Now {
    Wait,
    Loud,
    /// เบราว์เซอร์ไม่ยอมให้มีเสียงจนกว่าผู้เล่นจะกด
    Quiet,
    /// เบราว์เซอร์ไม่ยอมให้เล่นเองเลย เช่นมือถือโหมดประหยัดพลังงาน
    Stuck,
}

/// ยังไม่เคยเห็นคลิป และผู้เล่นไม่ได้ขอให้ลดการเคลื่อนไหวหรือประหยัดเน็ต
pub fn first_time() -> bool {
    let w = engine::window();
    let calm = w.match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    let get = |o: &JsValue, k: &str| js_sys::Reflect::get(o, &k.into()).unwrap_or(JsValue::UNDEFINED);
    let thrift = get(&get(&w.navigator(), "connection"), "saveData").is_truthy();
    !store::film_seen() && !calm && !thrift
}

/// ลองเล่นพร้อมเสียงก่อน ถ้าไม่ได้จึงเล่นแบบเงียบ สั่งเล่นครั้งแรกทันทีเพราะ Safari นับเฉพาะคำสั่งที่อยู่ในจังหวะกด
fn play(v: web_sys::HtmlVideoElement, loud: bool, now: RwSignal<Now>) {
    v.set_muted(!loud);
    let first = v.play();
    leptos::task::spawn_local(async move {
        let mut got = None;
        if let Ok(p) = first
            && JsFuture::from(p).await.is_ok()
        {
            got = Some(loud);
        }
        if got.is_none() && loud {
            v.set_muted(true);
            if let Ok(p) = v.play()
                && JsFuture::from(p).await.is_ok()
            {
                got = Some(false);
            }
        }
        // ปิดคลิปไปแล้วระหว่างรอ ไม่มีอะไรให้บอก
        let _ = now.try_set(got.map_or(Now::Stuck, |loud| if loud { Now::Loud } else { Now::Quiet }));
    });
}

#[component]
pub fn Film() -> impl IntoView {
    let s = state();
    let video = NodeRef::<Video>::new();
    let skip = NodeRef::<Button>::new();
    let now = RwSignal::new(Now::Wait);
    let part = RwSignal::new(0.0);
    let close = move || s.film.set(false);
    let start = move |loud: bool| {
        if let Some(v) = video.get_untracked() {
            play(v, loud, now);
        }
    };
    engine::with(|g| g.cinema(true));
    let hide = window_event_listener_untyped("visibilitychange", move |_| {
        let Some(v) = video.get_untracked() else { return };
        if engine::window().document().is_some_and(|d| d.hidden()) {
            let _ = v.pause();
        } else {
            start(now.get_untracked() != Now::Quiet);
        }
    });
    on_cleanup(move || {
        hide.remove();
        engine::with(|g| g.cinema(false));
    });
    Effect::new(move |_| {
        let (Some(v), Some(b)) = (video.get(), skip.get()) else { return };
        let volume = s.options.with_untracked(|o| o.volume);
        // ผู้เล่นปิดเสียงเกมไว้ คลิปก็เริ่มแบบเงียบ แต่กดเปิดได้
        v.set_volume(if volume > 0.0 { volume.into() } else { 0.6 });
        let _ = b.focus();
        start(volume > 0.0);
    });
    let size = engine::window();
    let side = |v: Result<JsValue, JsValue>| v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0);
    let tall = side(size.inner_height()) > side(size.inner_width());
    let src = if tall { "assets/film/tall.mp4" } else { "assets/film/wide.mp4" };
    let step = move |_| {
        if let Some(v) = video.get_untracked() {
            part.set(v.current_time() / v.duration().max(1.0));
        }
    };
    view! {
        <div class="film" role="dialog" aria-modal="true" aria-label="คลิปแนะนำเกม">
            <video node_ref=video src=src preload="auto" playsinline
                on:playing=move |_| store::keep_film_seen()
                on:timeupdate=step
                on:ended=move |_| close()
                on:error=move |_| {
                    s.tell("เปิดคลิปไม่ได้".into());
                    close();
                }
                on:click=move |_| if now.get_untracked() != Now::Loud { start(true) }></video>
            {move || match now.get() {
                Now::Wait => view! { <p>"กำลังโหลดคลิป"</p> }.into_any(),
                Now::Stuck => view! {
                    <button type="button" class="loud" on:click=move |_| start(true)><Icon name="play" />"เล่นคลิป"</button>
                }.into_any(),
                Now::Quiet => view! {
                    <button type="button" class="loud" on:click=move |_| start(true)><Icon name="sound" />"เปิดเสียง"</button>
                }.into_any(),
                Now::Loud => ().into_any(),
            }}
            <button type="button" class="skip" node_ref=skip on:click=move |_| s.end_film()>"ข้าม"</button>
            <i style:width=move || format!("{:.2}%", part.get() * 100.0)></i>
        </div>
    }
}
