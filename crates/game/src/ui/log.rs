//! สมุดบันทึก: 140 เรื่องจากท่องเอกภพ เรื่องที่ยังไม่พบจะบอกว่าต้องไปสแกนที่ไหน

use super::article::Article;
use super::icon::Icon;
use super::{state, title_of};
use leptos::html::Div;
use leptos::prelude::*;
use te_content::{Category, Topic, library};
use tg_sim::places::source_of;

#[component]
pub fn Log() -> impl IntoView {
    let s = state();
    if s.topic.with_untracked(|t| t.is_none()) && !s.touch {
        // เปิดมาแล้วเห็นเรื่องของที่ล่าสุดเลย
        s.topic.set(s.progress.with_untracked(|p| p.has(&p.at).then(|| p.at.clone())));
    }
    let open =
        Memo::new(move |_| s.topic.with(|t| t.as_deref().and_then(|t| library().topic(t))).map(|t| t.slug.as_str()));
    let first = open.get_untracked().and_then(|t| library().topic(t)).map_or(Category::SolarSystem, |t| t.category);
    let tab = RwSignal::new(first);
    let find = RwSignal::new(String::new());
    let known = Memo::new(move |_| s.progress.with(|p| p.topics()));
    let page = NodeRef::<Div>::new();
    Effect::new(move |_| {
        open.track();
        if let Some(p) = page.get() {
            p.set_scroll_top(0);
        }
    });
    let item = move |t: &'static Topic| {
        let have = known.with(|k| k.contains(t.slug.as_str()));
        view! {
            <li>
                <button
                    type="button"
                    class:locked=!have
                    aria-current=move || (open.get() == Some(t.slug.as_str())).then_some("true")
                    on:click=move |_| s.topic.set(Some(t.slug.clone()))
                >
                    <span>{t.th.as_str()}</span>
                    {(!have).then(|| view! { <Icon name="lock" /> })}
                </button>
            </li>
        }
    };
    view! {
        <div class="sheet log" role="dialog" aria-label="สมุดบันทึก" class:reading=move || open.get().is_some()>
            <header>
                <h2>"สมุดบันทึก"</h2>
                <p class="count">{move || format!("อ่านได้แล้ว {} จาก {} เรื่อง", known.with(|k| k.len()), library().topics.len())}</p>
                <button type="button" class="close" aria-label="ปิดสมุดบันทึก" on:click=move |_| s.panel.set(None)><Icon name="end" /></button>
            </header>
            <div class="body">
                <div class="index">
                    <input
                        type="search"
                        placeholder="ค้นหาเรื่อง"
                        aria-label="ค้นหาเรื่อง"
                        prop:value=move || find.get()
                        on:input=move |e| find.set(event_target_value(&e))
                    />
                    <div class="tabs">
                        {Category::ALL
                            .into_iter()
                            .map(|c| {
                                view! {
                                    <button
                                        type="button"
                                        aria-pressed=move || (tab.get() == c && find.get().trim().is_empty()).to_string()
                                        on:click=move |_| { find.set(String::new()); tab.set(c) }
                                    >
                                        {c.title()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <div class="topics">
                        {move || {
                            let q = find.get();
                            if q.trim().is_empty() {
                                library()
                                    .groups(tab.get())
                                    .into_iter()
                                    .map(|(g, ts)| view! { <h3>{g}</h3><ul>{ts.into_iter().map(item).collect_view()}</ul> })
                                    .collect_view()
                                    .into_any()
                            } else {
                                let hits = library().search(&q);
                                if hits.is_empty() {
                                    view! { <p class="none">"ไม่พบเรื่องนี้"</p> }.into_any()
                                } else {
                                    view! { <ul>{hits.into_iter().map(item).collect_view()}</ul> }.into_any()
                                }
                            }
                        }}
                    </div>
                </div>
                <div class="page" node_ref=page tabindex="0" role="region" aria-label="เนื้อหา">
                    <button type="button" class="link back" on:click=move |_| s.topic.set(None)><Icon name="back" />"กลับไปที่รายการ"</button>
                    {move || match open.get().and_then(|t| library().topic(t)) {
                        None => view! { <p class="none">"เลือกเรื่องทางซ้าย เรื่องที่ยังล็อกจะบอกว่าต้องไปสแกนอะไร"</p> }.into_any(),
                        Some(t) if known.with(|k| k.contains(t.slug.as_str())) => view! { <Article topic=t /> }.into_any(),
                        Some(t) => view! { <Locked topic=t /> }.into_any(),
                    }}
                </div>
            </div>
        </div>
    }
}

#[component]
fn Locked(topic: &'static Topic) -> impl IntoView {
    let s = state();
    source_of(&topic.slug).map(|p| {
        let name = title_of(p);
        view! {
            <article class="text">
                <h1>{topic.th.as_str()}</h1>
                <p class="en" lang="en">{topic.en.as_str()}</p>
                <p class="lead">{format!("ยังไม่ได้เก็บข้อมูลเรื่องนี้ ไปสแกน{name}แล้วกลับมาอ่านได้เลย")}</p>
                <button type="button" class="main" on:click=move |_| s.go(p.slug)>{format!("ไปที่ {name}")}</button>
            </article>
        }
    })
}
