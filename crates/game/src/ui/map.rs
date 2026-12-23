//! แผนที่ที่หมาย: ผังระบบสุริยะของวันนี้และรายการทุกที่ที่ไปได้

use super::icon::Icon;
use super::{State, state, title_of};
use crate::engine;
use leptos::prelude::*;
use te_content::library;
use tg_sim::places::{Group, PLACES, Place};
use tg_sim::text;

/// ย่อระยะแบบลอการิทึม ดาวพุธกับพลูโตจึงอยู่ในผังเดียวกันได้
fn shrink(x: f64, y: f64) -> (f64, f64) {
    let r = x.hypot(y);
    let k = (1.0 + r * 5.0).ln() / (1.0f64 + 50.0 * 5.0).ln() * 96.0;
    if r < 1e-9 { (0.0, 0.0) } else { (x / r * k, y / r * k) }
}

fn matches(p: &'static Place, q: &str) -> bool {
    let q = q.trim().to_lowercase();
    let topic = library().topic(p.slug);
    let mut names = vec![title_of(p), p.slug.replace('-', " "), p.group.title().to_string()];
    if let Some(t) = topic {
        names.extend([t.th.clone(), t.en.clone()]);
        names.extend(t.aka.iter().cloned());
    }
    names.iter().any(|n| n.to_lowercase().contains(&q))
}

#[component]
pub fn Map() -> impl IntoView {
    let s = state();
    let at = engine::with(|g| g.world.at).unwrap_or("solar");
    let here = Group::ALL.into_iter().find(|g| PLACES.iter().any(|p| p.system == at && p.group == *g));
    let group = RwSignal::new(here.unwrap_or(Group::Planets));
    let find = RwSignal::new(String::new());
    let list = move || -> Vec<&'static Place> {
        let q = find.get();
        if q.trim().is_empty() {
            PLACES.iter().filter(|p| p.group == group.get()).collect()
        } else {
            PLACES.iter().filter(|p| matches(p, &q)).collect()
        }
    };
    view! {
        <div class="sheet map" role="dialog" aria-label="แผนที่">
            <header>
                <h2>"ไปที่ไหนดี"</h2>
                <input
                    type="search"
                    placeholder="ค้นหาชื่อดาวหรือเหตุการณ์"
                    aria-label="ค้นหาที่หมาย"
                    autofocus=!s.touch
                    prop:value=move || find.get()
                    on:input=move |e| find.set(event_target_value(&e))
                />
                <button type="button" class="close" aria-label="ปิดแผนที่" on:click=move |_| s.panel.set(None)><Icon name="end" /></button>
            </header>
            <div class="body">
                <Chart />
                <div class="picks">
                    <div class="tabs" class:idle=move || !find.get().trim().is_empty()>
                        {Group::ALL
                            .into_iter()
                            .map(|g| {
                                view! {
                                    <button
                                        type="button"
                                        aria-pressed=move || (group.get() == g && find.get().trim().is_empty()).to_string()
                                        on:click=move |_| { find.set(String::new()); group.set(g) }
                                    >
                                        {g.title()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <ul>
                        {move || list().into_iter().map(|p| row(s, p, at)).collect_view()}
                    </ul>
                    {move || list().is_empty().then(|| view! { <p class="none">"ไม่พบที่หมายชื่อนี้ ลองพิมพ์คำที่สั้นลง"</p> })}
                </div>
            </div>
        </div>
    }
}

fn row(s: State, p: &'static Place, at: &'static str) -> impl IntoView {
    let known = s.progress.with(|x| x.has(p.slug));
    let local = p.system == at && p.moment.is_none();
    let far = if p.moment.is_some() {
        "เหตุการณ์ตามวันจริง".to_string()
    } else if let Some(d) = engine::with(|g| g.distance_to(p.slug)).flatten().filter(|_| local) {
        format!("ห่าง {}", text::distance(d))
    } else if p.ly > 0.0 {
        format!("{} ปีแสงจากโลก", text::big(p.ly))
            .replace("ล้าน ปีแสง", "ล้านปีแสง")
            .replace(".00 ", " ")
            .replace(".0 ", " ")
    } else if p.system == "solar" {
        "ในระบบสุริยะ".to_string()
    } else {
        "ฉากจำลอง".to_string()
    };
    let word = match (p.moment.is_some(), local) {
        (true, _) => "ข้ามเวลาไป",
        (_, true) => "บินไป",
        _ => "วาร์ปไป",
    };
    view! {
        <li>
            <button type="button" on:click=move |_| s.go(p.slug)>
                <b>{title_of(p)}</b>
                <small>{far}</small>
                <span class="done">{known.then(|| view! { <Icon name="check" /> })}</span>
                <span class="verb">{word}</span>
            </button>
        </li>
    }
}

#[component]
fn Chart() -> impl IntoView {
    let s = state();
    let marks = engine::with(|g| g.chart()).unwrap_or_default();
    if marks.is_empty() {
        return view! { <p class="away">"ตอนนี้อยู่นอกระบบสุริยะ ผังดาวเคราะห์จะกลับมาเมื่อวาร์ปกลับ"</p> }.into_any();
    }
    let rings = marks
        .iter()
        .filter(|m| !m.0.is_empty())
        .map(|m| {
            let (x, y) = shrink(m.2, m.3);
            view! { <circle r=format!("{:.2}", x.hypot(y)) class="orbit" /> }
        })
        .collect_view();
    // เลื่อนชื่อขึ้นลงไม่ให้ทับกัน
    let mut used: Vec<(f64, f64, f64)> = Vec::new();
    let dots = marks
        .into_iter()
        .map(|(slug, name, x, y)| {
            let (x, y) = shrink(x, y);
            let wide = name.chars().filter(|c| !matches!(*c as u32, 0xE31 | 0xE34..=0xE3A | 0xE47..=0xE4E)).count()
                as f64
                * 3.7;
            let end = if x > 40.0 { "end" } else { "start" };
            let dx = if x > 40.0 { -4.0 } else { 4.0 };
            if slug.is_empty() {
                return view! {
                    <g transform=format!("translate({x:.2} {y:.2})") class="me"><path d="M0-4 3 3 0 1.4-3 3z" /></g>
                }
                .into_any();
            }
            let left = if x > 40.0 { x + dx - wide } else { x + dx };
            let free = |dy: f64| used.iter().all(|u| (u.2 - y - dy).abs() > 6.4 || left > u.1 || left + wide < u.0);
            let dy = [0.0, -4.0, 5.0, -7.0, 8.0].into_iter().find(|d| free(*d)).unwrap_or(0.0);
            used.push((left, left + wide, y + dy));
            view! {
                <g transform=format!("translate({x:.2} {y:.2})") class="dot" on:click=move |_| s.go(slug)>
                    <circle r="6" class="hit" />
                    <circle r="1.9" />
                    <text x=dx y=format!("{:.1}", dy + 1.6) text-anchor=end>{name}</text>
                </g>
            }
            .into_any()
        })
        .collect_view();
    view! {
        <figure class="chart">
            <svg viewBox="-104 -104 208 208" aria-hidden="true">
                {rings}
                <circle r="2.6" class="sun" />
                {dots}
            </svg>
            <figcaption>"ตำแหน่งดาวเคราะห์จริงของวันที่ในเกม มองจากเหนือระนาบวงโคจร ระยะย่อแบบลอการิทึม สามเหลี่ยมคือยานของคุณ"</figcaption>
        </figure>
    }
    .into_any()
}
