//! หน้าปัดและปุ่มระหว่างบิน

use super::icon::Icon;
use super::{Card, Panel, act, can_fill, fill_screen, lead, state, title_of, topics_of};
use crate::engine::{self, Act, Hud, window};
use leptos::prelude::*;
use te_content::library;
use tg_sim::hazard::HEAT_LIMIT;
use tg_sim::missions::MISSIONS;
use tg_sim::text;

/// คืนการบังคับให้แป้นพิมพ์หลังคลิกด้วยเมาส์ คนที่ใช้ Tab ยังอยู่ที่ปุ่มเดิม
fn let_go(e: &web_sys::MouseEvent) {
    if e.detail() > 0
        && let Some(c) = window().document().and_then(|d| d.query_selector("canvas").ok().flatten())
    {
        let _ = wasm_bindgen::JsCast::unchecked_into::<web_sys::HtmlElement>(c).focus();
    }
}

#[component]
pub fn Dash() -> impl IntoView {
    let s = state();
    let h = s.hud;
    view! {
        <div class="hud" class:danger=move || h.with(|h| h.danger) class:away=move || s.panel.get() == Some(Panel::Hangar) on:contextmenu=move |e| e.prevent_default()>
            <TopBar />
            <Mission />
            <Notices />
            <div class="dash">
                <Gauges />
                <Speed />
                <Aim />
                <Tools />
            </div>
        </div>
    }
}

#[component]
fn TopBar() -> impl IntoView {
    let s = state();
    let h = s.hud;
    let count = Memo::new(move |_| s.progress.with(|p| p.topics().len()));
    // บนมือถือปุ่มที่ใช้น้อยพับอยู่ในเมนู
    let menu = RwSignal::new(false);
    let open = move |p: Panel| {
        move |_| {
            menu.set(false);
            s.panel.update(|x| *x = if *x == Some(p) { None } else { Some(p) });
        }
    };
    view! {
        <header class="bar">
            <div class="where">
                <b>{move || h.with(|h| h.place.clone())}</b>
                <button type="button" on:click=open(Panel::Time) title="เวลา (T)" aria-expanded=move || (s.panel.get() == Some(Panel::Time)).to_string()>
                    {move || h.with(|h| format!("{} {} UTC", h.date, h.time))}
                    <span class="rate">{move || h.with(|h| format!("เวลา ×{}", text::commas(h.rate)))}</span>
                </button>
                {move || h.with(|h| h.fps).map(|(fps, scale)| view! {
                    <output class="fps">{format!("{fps} FPS")}{(scale < 100).then(|| format!(" · ความละเอียด {scale}%"))}</output>
                })}
            </div>
            <nav aria-label="เมนู">
                <button type="button" on:click=open(Panel::Map) title="แผนที่ (M)"><Icon name="map" /><span>"แผนที่"</span><kbd>"M"</kbd></button>
                <button type="button" on:click=open(Panel::Log) title="สมุดบันทึก (L)">
                    <Icon name="log" />
                    <span>"บันทึก "{move || format!("{}/{}", count.get(), library().topics.len())}</span>
                    <kbd>"L"</kbd>
                </button>
                <button type="button" class="more" class:gift=move || s.gift.get() aria-label="เมนู" aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|m| *m = !*m)>
                    <Icon name="menu" />
                </button>
                {move || menu.get().then(|| view! { <button type="button" class="veil" tabindex="-1" aria-label="ปิดเมนู" on:click=move |_| menu.set(false)></button> })}
                <div class="rest" class:open=move || menu.get()>
                    <button type="button" class:gift=move || s.gift.get() on:click=open(Panel::Hangar) title="โรงเก็บยาน (G)" aria-label="โรงเก็บยาน"><Icon name="ship" /><span>"โรงเก็บยาน"</span></button>
                    <button type="button" on:click=open(Panel::Options) title="ตั้งค่า (O)" aria-label="ตั้งค่า"><Icon name="options" /><span>"ตั้งค่า"</span></button>
                    <button type="button" on:click=open(Panel::Help) title="วิธีเล่น (H)" aria-label="วิธีเล่น"><Icon name="help" /><span>"วิธีเล่น"</span></button>
                    {(s.touch && can_fill()).then(|| view! {
                        <button type="button" on:click=move |_| { menu.set(false); fill_screen() } aria-label="เต็มจอ"><Icon name="full" /><span>"เต็มจอ"</span></button>
                    })}
                </div>
            </nav>
        </header>
    }
}

/// แทนชื่อปุ่มในข้อความภารกิจตามอุปกรณ์
fn fill(text: &str, touch: bool) -> String {
    let words: [(&str, &str, &str); 7] = [
        ("{turn}", "การลากเมาส์หรือปุ่มลูกศร", "การลากนิ้วบนจอ"),
        ("{throttle}", "ล้อเมาส์หรือปุ่ม W", "แถบคันเร่ง"),
        ("{stop}", "ปุ่ม X", "ปุ่ม หยุด"),
        ("{scan}", "Space", "ปุ่ม สแกน"),
        ("{go}", "F", "ปุ่ม ไปหาเป้า"),
        ("{map}", "แผนที่ (M)", "แผนที่"),
        ("{assist}", "ปุ่ม Z", "ปุ่ม ช่วยบิน"),
    ];
    words.iter().fold(text.to_string(), |t, w| t.replace(w.0, if touch { w.2 } else { w.1 }))
}

#[component]
fn Mission() -> impl IntoView {
    let s = state();
    let at = Memo::new(move |_| s.hud.with(|h| h.mission));
    move || {
        if !s.missions.get() {
            return None;
        }
        let (m, step) = at.get();
        let mission = MISSIONS.get(m)?;
        let now = mission.steps.get(step)?;
        let n = mission.steps.len();
        Some(view! {
            <section class="mission" aria-label="ภารกิจ">
                <p class="count">{format!("ภารกิจ {} จาก {}", m + 1, MISSIONS.len())}</p>
                <h2>{mission.title}</h2>
                {(step == 0).then(|| view! { <p class="intro">{mission.intro}</p> })}
                <p class="todo" role="status">{fill(now.text, s.touch)}</p>
                <div class="steps">
                    {(0..n).map(|i| view! { <i class:done=i < step class:now=i == step></i> }).collect_view()}
                    <button type="button" class="link" on:click=move |e| { s.missions.set(false); let_go(&e) }>"ซ่อน"</button>
                </div>
            </section>
        })
    }
}

#[component]
fn Notices() -> impl IntoView {
    let s = state();
    let h = s.hud;
    let warp = Memo::new(move |_| h.with(|h| h.warp.clone()));
    let dead = Memo::new(move |_| h.with(|h| h.dead));
    let alarm = Memo::new(move |_| h.with(|h| if h.dead { "" } else { h.alarm }));
    view! {
        <div class="alerts" role="alert">
            {move || (!alarm.get().is_empty()).then(|| view! { <p class="alarm">{alarm.get()}</p> })}
            {move || s.say.get().map(|t| view! { <p class="say">{t}</p> })}
        </div>
        {move || {
            warp.get().map(|(name, tunnel)| {
                view! {
                    <div class="middle">
                        <p class="big">{if tunnel { format!("กำลังวาร์ปไป {name}") } else { format!("ชาร์จวาร์ปไป {name}") }}</p>
                        <p>"วาร์ปเป็นเรื่องสมมติ ยังไม่มีวิธีเดินทางเร็วกว่าแสงที่ทำได้จริง"</p>
                        {(!tunnel).then(|| view! { <button type="button" on:click=move |e| { act(Act::Go); let_go(&e) }>"ยกเลิก"</button> })}
                    </div>
                }
            })
        }}
        {move || {
            dead.get().then(|| view! {
                <div class="middle lost" role="alert">
                    <p class="big">"เสียยานแล้ว"</p>
                    <p>{s.lost.get()}</p>
                    <p>"กำลังพากลับไปจุดปลอดภัยล่าสุด"</p>
                </div>
            })
        }}
        {move || s.card.get().map(|c| view! { <FoundCard card=c /> })}
    }
}

#[component]
fn FoundCard(card: Card) -> impl IntoView {
    let s = state();
    let p = card.place;
    let topics = topics_of(p);
    let first = topics.first().map(|t| t.slug.clone()).unwrap_or_default();
    let more = topics.len();
    let head = match (card.found, card.new) {
        (false, _) => "ถึงแล้ว",
        (true, true) => "พบใหม่",
        (true, false) => "สแกนซ้ำ",
    };
    let hint = if s.touch {
        "แตะ สแกน เพื่อเก็บข้อมูล"
    } else {
        "กด Space เพื่อสแกน"
    };
    view! {
        <aside class="card" class:new=card.new role="status">
            <p class="count">{head}</p>
            <h2>{title_of(p)}</h2>
            {card.found.then(|| view! { <p class="lead">{lead(&first)}</p> })}
            {(!p.note.is_empty()).then(|| view! { <p class="made">{p.note}</p> })}
            {if card.found {
                view! {
                    <button type="button" class="main" on:click=move |_| s.read(&first)>
                        {if more > 1 { format!("อ่าน {more} เรื่องที่ได้มา") } else { "อ่านเรื่องนี้".to_string() }}
                    </button>
                }
                    .into_any()
            } else {
                view! { <p class="hint">{hint}</p> }.into_any()
            }}
            <button type="button" class="close" aria-label="ปิด" on:click=move |e| { s.card.set(None); let_go(&e) }><Icon name="end" /></button>
        </aside>
    }
}

/// มาตรหนึ่งแถว `level` 0–100
#[component]
fn Gauge(
    label: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] level: Signal<f64>,
    #[prop(into)] bad: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="gauge" class:bad=move || bad.get()>
            <span>{label}</span>
            <i><b style:width=move || format!("{:.0}%", level.get().clamp(0.0, 100.0))></b></i>
            <output>{move || value.get()}</output>
        </div>
    }
}

#[component]
fn Gauges() -> impl IntoView {
    let h = state().hud;
    let get = move |f: fn(&Hud) -> String| Signal::derive(move || h.with(f));
    let num = move |f: fn(&Hud) -> f64| Signal::derive(move || h.with(f));
    let bad = move |f: fn(&Hud) -> bool| Signal::derive(move || h.with(f));
    let dose = |h: &Hud| {
        if h.dose < 0.01 { "ปกติ".to_string() } else { format!("{:.1} Sv/วัน", h.dose) }
    };
    view! {
        <div class="gauges">
            <Gauge label="ตัวถัง" value=get(|h| format!("{}%", h.hull)) level=num(|h| h.hull.into()) bad=bad(|h| h.hull < 40) />
            <Gauge
                label="ผิวยาน"
                value=get(|h| format!("{} °C", text::commas(f64::from(h.temp) - 273.0)))
                level=num(|h| f64::from(h.temp) / HEAT_LIMIT * 100.0)
                bad=bad(|h| f64::from(h.temp) > HEAT_LIMIT * 0.88)
            />
            <Gauge label="รังสี" value=get(dose) level=num(|h| (h.dose * 100.0 + 1.0).ln() * 11.0) bad=bad(|h| h.dose > 20.0) />
            {move || {
                h.with(|h| {
                    (h.clock < 99.95 || h.ahead >= 1.0).then(|| {
                        let tail = if h.ahead >= 1.0 { format!(" โลกเดินนำไป {}", text::duration(h.ahead)) } else { String::new() };
                        view! { <p class="clock">{format!("นาฬิกายานเดิน {:.1}% ของโลก{tail}", h.clock)}</p> }
                    })
                })
            }}
        </div>
    }
}

#[component]
fn Speed() -> impl IntoView {
    let h = state().hud;
    let mode = move || {
        h.with(|h| {
            if h.pilot {
                "บินอัตโนมัติ (ความเร็วสมมติ)"
            } else if h.cruise {
                "โหมดเร่ง (ความเร็วสมมติ)"
            } else if h.slow {
                "ยังไกลมาก เปิดโหมดเร่งจะไปได้เร็วกว่านี้"
            } else if h.assist {
                "ความเร็วเทียบกับดาวใกล้สุด"
            } else {
                "ลอยอิสระตามแรงโน้มถ่วงจริง"
            }
        })
    };
    view! {
        <div class="speed">
            <output class="fast">{move || h.with(|h| h.speed.clone())}</output>
            <p>{mode}</p>
            {if state().touch {
                view! { <Lever /> }.into_any()
            } else {
                view! {
                    <label class="throttle">
                        <span>"คันเร่ง"</span>
                        <input
                            type="range"
                            min="-25"
                            max="100"
                            step="1"
                            prop:value=move || h.with(|h| h.throttle).to_string()
                            on:input=move |e| {
                                let v = event_target_value(&e).parse::<f64>().unwrap_or(0.0);
                                engine::with(|g| g.set_throttle(v / 100.0));
                            }
                            on:change=move |e| {
                                let _ = event_target::<web_sys::HtmlElement>(&e).blur();
                            }
                        />
                        <output>{move || format!("{}%", h.with(|h| h.throttle))}</output>
                    </label>
                }
                    .into_any()
            }}
        </div>
    }
}

/// คันเร่งสำหรับนิ้ว แตะหรือลากตรงไหนของแถบก็ได้ แนวนอนหรือแนวตั้งตามทรงที่ CSS กำหนด
#[component]
fn Lever() -> impl IntoView {
    const EDGE: f64 = 16.0;
    let h = state().hud;
    let v = move || h.with(|h| h.throttle);
    let set = move |e: &web_sys::PointerEvent| {
        let r = event_target::<web_sys::Element>(e).get_bounding_client_rect();
        let (x, y) = (f64::from(e.client_x()) - r.left(), r.bottom() - f64::from(e.client_y()));
        let (at, long) = if r.width() > r.height() { (x, r.width()) } else { (y, r.height()) };
        let k = ((at - EDGE) / (long - 2.0 * EDGE).max(1.0)).clamp(0.0, 1.0) * 1.25 - 0.25;
        // ช่วงกว้างรอบศูนย์ให้หยุดได้โดยไม่ต้องเล็ง
        let k = if k.abs() < 0.05 { 0.0 } else { k };
        engine::with(|g| g.set_throttle(k));
        h.update(|h| h.throttle = (k * 100.0).round() as i32);
    };
    view! {
        <div
            class="lever"
            role="slider"
            tabindex="0"
            aria-label="คันเร่ง"
            aria-valuemin="-25"
            aria-valuemax="100"
            aria-valuenow=move || v().to_string()
            style:--v=move || format!("{:.3}", (f64::from(v()) + 25.0) / 125.0)
            on:pointerdown=move |e| {
                let _ = event_target::<web_sys::Element>(&e).set_pointer_capture(e.pointer_id());
                set(&e);
            }
            on:pointermove=move |e| if e.buttons() != 0 { set(&e) }
        >
            <i></i>
            <b></b>
            <output>{move || format!("{}%", v())}</output>
        </div>
    }
}

#[component]
fn Aim() -> impl IntoView {
    let s = state();
    let t = Memo::new(move |_| s.hud.with(|h| h.target.clone()));
    view! {
        <div class="aim">
            {move || match t.get() {
                None => view! { <p>"ยังไม่ได้เลือกเป้า เปิดแผนที่หรือแตะชื่อดาวบนจอ"</p> }.into_any(),
                Some(t) => {
                    view! {
                        <p>{match t.shade {
                            Some(p) => format!("เป้าหมาย (อยู่ในเงา{p})"),
                            None if t.known => "เป้าหมาย (สแกนแล้ว)".into(),
                            None => "เป้าหมาย".into(),
                        }}</p>
                        <b>{t.name}</b>
                        <output>{t.dist} {t.eta.map(|e| format!(" · ถึงในราว {e}"))}</output>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

#[component]
fn Tools() -> impl IntoView {
    let s = state();
    let h = s.hud;
    let tool = move |a: Act,
                     icon: &'static str,
                     label: &'static str,
                     key: &'static str,
                     on: Signal<bool>,
                     off: Signal<bool>| {
        view! {
            <button
                type="button"
                aria-pressed=move || on.get().to_string()
                class:off=move || off.get()
                title=format!("{label} ({key})")
                on:click=move |e| { act(a); let_go(&e) }
            >
                <Icon name=icon />
                <span>{label}</span>
                <kbd>{key}</kbd>
            </button>
        }
    };
    let is = move |f: fn(&Hud) -> bool| Signal::derive(move || h.with(f));
    let no = Signal::derive(|| false);
    let pilot = is(|h| h.pilot || h.warp.is_some());
    let hold = move |on: bool| {
        move |_: web_sys::PointerEvent| {
            engine::with(|g| g.input.boost = on);
        }
    };
    view! {
        <div class="tools" role="toolbar" aria-label="ระบบยาน">
            {move || {
                let k = h.with(|h| h.scan);
                view! {
                    <button
                        type="button"
                        class="scan"
                        class:ready=move || h.with(|h| h.fresh)
                        style:--k=k.map(|k| format!("{k}%")).unwrap_or("0%".into())
                        title="สแกน (Space)"
                        on:click=move |e| { act(Act::Scan); let_go(&e) }
                    >
                        <Icon name="scan" />
                        <span>{k.map_or("สแกน".to_string(), |k| format!("{k}%"))}</span>
                        <kbd>"Space"</kbd>
                    </button>
                }
            }}
            {tool(Act::Go, "go", "ไปหาเป้า", "F", pilot, no)}
            {tool(Act::Cruise, "cruise", "โหมดเร่ง", "C", is(|h| h.cruise), is(|h| h.cruise_only))}
            {tool(Act::Assist, "assist", "ช่วยบิน", "Z", is(|h| h.assist), is(|h| h.cruise_only))}
            {tool(Act::Stop, "stop", "หยุด", "X", no, no)}
            {tool(Act::View, "view", "มุมกล้อง", "V", is(|h| h.chase), no)}
            {s.touch.then(|| view! {
                <button type="button" on:pointerdown=hold(true) on:pointerup=hold(false) on:pointercancel=hold(false) on:pointerleave=hold(false)>
                    <Icon name="boost" />
                    <span>"เร่งพิเศษ"</span>
                </button>
            })}
        </div>
    }
}
