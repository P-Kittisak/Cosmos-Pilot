//! โรงเก็บยาน: ดูยานรอบตัวและเลือกสกินที่ได้จากภารกิจ

use super::icon::Icon;
use super::state;
use crate::engine;
use leptos::prelude::*;
use te_scenes::frame::Rgb;
use tg_sim::missions::MISSIONS;
use tg_sim::skins::{SKINS, owned, worn};

fn css(c: Rgb) -> String {
    let [r, g, b] = c.map(|v| (v * 255.0) as u8);
    format!("rgb({r} {g} {b})")
}

#[component]
pub fn Hangar() -> impl IntoView {
    let s = state();
    let now = Memo::new(move |_| s.progress.with(|p| worn(s.options.with(|o| o.skin).into(), p)));
    let seen = RwSignal::new(now.get_untracked());
    s.gift.set(false);
    Effect::new(move |_| {
        let i = seen.get();
        engine::with(|g| g.showcase(Some(i)));
    });
    on_cleanup(|| {
        engine::with(|g| g.showcase(None));
    });
    let have = move || s.progress.with(|p| (0..SKINS.len()).filter(|i| owned(*i, p)).count());
    let pick = move |i: usize| {
        seen.set(i);
        if s.progress.with_untracked(|p| owned(i, p)) {
            s.options.update(|o| o.skin = i as u8);
        }
    };
    let row = move |i: usize| {
        let (skin, l) = (&SKINS[i], &SKINS[i].look);
        let has = move || s.progress.with(|p| owned(i, p));
        let paint = format!("--a:{};--b:{};--c:{};--d:{}", css(l.paint), css(l.alt), css(l.accent), css(l.dark));
        view! {
            <li>
                <button type="button" class:locked=move || !has() aria-current=move || (seen.get() == i).then_some("true") on:click=move |_| pick(i)>
                    <i class="paint" style=paint></i>
                    <b>{skin.name}</b>
                    <small>
                        {move || if has() { skin.about.to_string() } else { format!("จบภารกิจ “{}” เพื่อรับ", MISSIONS[i - 1].title) }}
                    </small>
                    <span class="mark">
                        {move || if !has() {
                            view! { <Icon name="lock" /> }.into_any()
                        } else if now.get() == i {
                            view! { "ใช้อยู่" }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </span>
                </button>
            </li>
        }
    };
    view! {
        <div class="bay" role="dialog" aria-label="โรงเก็บยาน">
            <header>
                <h2>"โรงเก็บยาน"</h2>
                <span>{move || format!("มีแล้ว {} จาก {} สกิน", have(), SKINS.len())}</span>
                <button type="button" class="close" aria-label="ปิดโรงเก็บยาน" on:click=move |_| s.panel.set(None)><Icon name="end" /></button>
            </header>
            <ul>{(0..SKINS.len()).map(row).collect_view()}</ul>
            <p>"ลากเพื่อหมุนยาน สกินที่ล็อกอยู่กดลองดูได้"</p>
        </div>
    }
}
