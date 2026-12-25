//! หน้าจอทั้งหมดของเกม รับค่าจากเครื่องยนต์ผ่าน `Out` และสั่งกลับด้วย `engine::with`

mod article;
mod film;
mod hangar;
mod hud;
mod icon;
mod log;
mod map;
mod panels;

use crate::engine::{self, Act, Hud, Options, Out, name_of};
use leptos::html::{Canvas, Div};
use leptos::prelude::*;
use std::time::Duration;
use te_content::{library, plain};
use tg_sim::missions::MISSIONS;
use tg_sim::places::{Place, place, unlocks};
use tg_sim::progress::Progress;
use tg_sim::skins::SKINS;
use tg_sim::world::Event;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Panel {
    Map,
    Log,
    Time,
    Help,
    Options,
    Hangar,
}

/// การ์ดแจ้งเมื่อถึงที่หมายหรือสแกนเสร็จ
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Card {
    pub place: &'static Place,
    pub found: bool,
    pub new: bool,
}

#[derive(Clone, Copy)]
pub struct State {
    pub hud: RwSignal<Hud>,
    pub panel: RwSignal<Option<Panel>>,
    pub progress: RwSignal<Progress>,
    /// หัวข้อที่เปิดในสมุดบันทึก
    pub topic: RwSignal<Option<String>>,
    pub card: RwSignal<Option<Card>>,
    pub say: RwSignal<Option<String>>,
    pub lost: RwSignal<&'static str>,
    pub title: RwSignal<bool>,
    pub missions: RwSignal<bool>,
    pub options: RwSignal<Options>,
    pub touch: bool,
    /// ได้สกินใหม่แต่ยังไม่ได้เปิดดู
    pub gift: RwSignal<bool>,
    /// คลิปแนะนำเกมกำลังเปิดอยู่
    pub film: RwSignal<bool>,
    broken: RwSignal<Option<String>>,
    /// นับรุ่นของข้อความ ตัวจับเวลาเก่าจะได้ไม่ลบข้อความใหม่
    turn: RwSignal<u32>,
}

pub fn state() -> State {
    expect_context::<State>()
}

impl State {
    fn hear(self, o: Out) {
        match o {
            Out::Hud(h) => {
                if self.hud.with_untracked(|x| *x != *h) {
                    self.hud.set(*h);
                }
            }
            Out::Panel(a) => self.toggle(a),
            Out::Say(s) => self.tell(s),
            Out::Broken(e) => {
                self.film.set(false);
                self.broken.set(Some(e));
            }
            Out::World(e) => self.event(e),
        }
    }

    pub fn tell(self, s: String) {
        self.say.set(Some(s));
        self.later(4500, move || self.say.set(None));
    }

    fn later(self, ms: u64, f: impl FnOnce() + 'static) {
        self.turn.update(|t| *t += 1);
        let mine = self.turn.get_untracked();
        set_timeout(
            move || {
                if self.turn.get_untracked() == mine {
                    f();
                }
            },
            Duration::from_millis(ms),
        );
    }

    fn event(self, e: Event) {
        match e {
            Event::Arrived(slug) => {
                if let Some(p) = place(slug) {
                    self.show(Card { place: p, found: false, new: false }, 11_000);
                }
                let dark = engine::with(|g| {
                    let w = &g.world;
                    w.target.and_then(|t| w.sys.shade(t, w.jd)).map(|p| engine::body_name(w.sys.bodies[p].slug))
                });
                if let Some(p) = dark.flatten() {
                    self.tell(format!("{}กำลังอยู่ในเงา{p} จึงมืดสนิท เร่งเวลาให้พ้นเงาได้", engine::body_name(slug)));
                }
            }
            Event::Found { place, new } => {
                self.refresh();
                self.show(Card { place, found: true, new }, 20_000);
            }
            Event::StepDone => self.refresh(),
            Event::MissionDone(i) => {
                self.refresh();
                self.gift.set(true);
                let end =
                    if i + 1 == MISSIONS.len() { "ครบทุกภารกิจแล้ว · " } else { "" };
                let (done, skin) = (MISSIONS[i].title, SKINS[i + 1].name);
                self.tell(format!("สำเร็จ: {done} · {end}ได้สกินยาน “{skin}” เปลี่ยนได้ในโรงเก็บยาน"));
            }
            Event::Lost(why) => {
                self.card.set(None);
                self.lost.set(why);
            }
            Event::Restored => self.tell("กลับมาที่จุดปลอดภัยล่าสุดแล้ว".into()),
            Event::WarpStart => self.card.set(None),
            Event::WarpEnd => {}
            Event::Notice(s) => self.tell(s.into()),
        }
    }

    fn show(self, c: Card, ms: u64) {
        self.card.set(Some(c));
        set_timeout(
            move || {
                if self.card.get_untracked() == Some(c) && self.panel.get_untracked().is_none() {
                    self.card.set(None);
                }
            },
            Duration::from_millis(ms),
        );
    }

    pub fn refresh(self) {
        if let Some(p) = engine::with(|g| g.world.progress.clone()) {
            self.progress.set(p);
        }
    }

    fn toggle(self, a: Act) {
        if self.film.get_untracked() {
            if a == Act::Close {
                self.end_film();
            }
            return;
        }
        if self.title.get_untracked() {
            if a == Act::Close {
                self.panel.set(None);
            }
            return;
        }
        let want = match a {
            Act::Map => Panel::Map,
            Act::Log => Panel::Log,
            Act::Time => Panel::Time,
            Act::Help => Panel::Help,
            Act::Options => Panel::Options,
            Act::Hangar => Panel::Hangar,
            Act::Mute => {
                self.options.update(|o| o.volume = if o.volume > 0.0 { 0.0 } else { 0.6 });
                let on = self.options.get_untracked().volume > 0.0;
                return self.tell(if on { "เปิดเสียงแล้ว" } else { "ปิดเสียงแล้ว" }.into());
            }
            Act::Fps => return self.options.update(|o| o.fps = !o.fps),
            Act::Close => {
                if self.panel.get_untracked().is_none() {
                    self.card.set(None);
                }
                return self.panel.set(None);
            }
            _ => return,
        };
        self.panel.update(|p| *p = if *p == Some(want) { None } else { Some(want) });
    }

    /// ผู้เล่นปิดคลิปเอง นับว่าเห็นแล้วแม้คลิปยังโหลดไม่ทัน
    fn end_film(self) {
        crate::store::keep_film_seen();
        self.film.set(false);
    }

    /// เปิดบทความในสมุดบันทึก
    pub fn read(self, slug: &str) {
        self.topic.set(Some(slug.to_string()));
        self.card.set(None);
        self.panel.set(Some(Panel::Log));
    }

    /// เดินทางไปสถานที่แล้วปิดแผง
    pub fn go(self, slug: &'static str) {
        self.panel.set(None);
        engine::with(|g| {
            g.covered = false;
            g.go(slug);
        });
    }

    fn begin(self, missions: bool) {
        self.missions.set(missions);
        self.title.set(false);
        engine::with(engine::Engine::begin);
    }
}

pub fn act(a: Act) {
    engine::with(|g| g.act(a));
}

#[component]
pub fn App() -> impl IntoView {
    let coarse = engine::window().match_media("(pointer: coarse)").ok().flatten().is_some_and(|m| m.matches());
    let s = State {
        hud: RwSignal::new(Hud::default()),
        panel: RwSignal::new(None),
        progress: RwSignal::new(Progress::default()),
        topic: RwSignal::new(None),
        card: RwSignal::new(None),
        say: RwSignal::new(None),
        lost: RwSignal::new(""),
        title: RwSignal::new(true),
        missions: RwSignal::new(true),
        options: RwSignal::new(crate::store::options()),
        touch: coarse,
        gift: RwSignal::new(false),
        film: RwSignal::new(film::first_time()),
        broken: RwSignal::new(None),
        turn: RwSignal::new(0),
    };
    provide_context(s);
    let canvas = NodeRef::<Canvas>::new();
    let over = NodeRef::<Div>::new();
    Effect::new(move |_| {
        let (Some(c), Some(o)) = (canvas.get(), over.get()) else { return };
        match engine::start(c, o.into(), coarse, move |x| s.hear(x)) {
            Ok(()) => s.refresh(),
            Err(e) => {
                s.film.set(false);
                s.broken.set(Some(e));
            }
        }
    });
    Effect::new(move |_| {
        let p = s.panel.get();
        engine::with(|g| g.cover(p.is_some_and(|p| p != Panel::Time)));
        if p.is_none()
            && let Some(c) = canvas.get_untracked()
        {
            let _ = c.focus();
        }
    });
    Effect::new(move |_| {
        let mut o = s.options.get();
        engine::with(|g| {
            // มุมมองกล้องเปลี่ยนจากปุ่มในเกมเท่านั้น
            o.chase = g.options.chase;
            g.set_options(o);
        });
    });
    view! {
        <canvas node_ref=canvas tabindex="0" aria-label="มุมมองจากยาน ลากเพื่อหันยาน"></canvas>
        <div class="over" node_ref=over aria-hidden="true"></div>
        {move || match s.broken.get() {
            Some(e) => view! { <Broken why=e /> }.into_any(),
            None if s.title.get() => view! { <Title /> }.into_any(),
            None => view! { <hud::Dash /> }.into_any(),
        }}
        {move || {
            s.panel.get().map(|p| match p {
                Panel::Map => view! { <map::Map /> }.into_any(),
                Panel::Log => view! { <log::Log /> }.into_any(),
                Panel::Time => view! { <panels::Time /> }.into_any(),
                Panel::Help => view! { <panels::Help /> }.into_any(),
                Panel::Options => view! { <panels::Settings /> }.into_any(),
                Panel::Hangar => view! { <hangar::Hangar /> }.into_any(),
            })
        }}
        {move || s.film.get().then(|| view! { <film::Film /> })}
    }
}

#[component]
fn Broken(why: String) -> impl IntoView {
    view! {
        <main class="title">
            <h1>"นักบินเอกภพ"</h1>
            <p>"เปิดเกมไม่ได้: "{why}</p>
            <p>"ลองใช้ Chrome, Edge, Firefox หรือ Safari รุ่นใหม่ และเปิดการเร่งความเร็วด้วยการ์ดจอในการตั้งค่าของเบราว์เซอร์"</p>
        </main>
    }
}

#[component]
fn Title() -> impl IntoView {
    let s = state();
    let played = move || s.progress.with(|p| p.seconds > 5.0 || p.places() > 0);
    let done = move || s.progress.with(|p| p.mission >= MISSIONS.len());
    let now = move || s.progress.with(|p| MISSIONS.get(p.mission).map_or("ครบทุกภารกิจแล้ว", |m| m.title)).to_string();
    view! {
        <main class="title">
            <h1>"นักบินเอกภพ"</h1>
            <p class="tag-line">"ขับยานไปดูดาวและเหตุการณ์ในเอกภพด้วยตัวเอง ขนาด ระยะ และตำแหน่งดาวในระบบสุริยะเป็นของจริงของวันนี้"</p>
            <div class="starts">
                <button type="button" class="main" on:click=move |_| s.begin(!done())>
                    <b>{move || if played() { "เล่นต่อ" } else { "เริ่มหัดบิน" }}</b>
                    <small>
                        {move || {
                            if played() {
                                format!("{} · อ่านได้แล้ว {} จาก {} เรื่อง", now(), s.progress.with(|p| p.topics().len()), library().topics.len())
                            } else {
                                "ภารกิจแรกสอนบังคับยาน ใช้เวลาราวสองนาที".to_string()
                            }
                        }}
                    </small>
                </button>
                <button type="button" on:click=move |_| s.begin(false)>
                    <b>"บินอิสระ"</b>
                    <small>"ไม่มีภารกิจ ไปที่ไหนก็ได้"</small>
                </button>
            </div>
            <button type="button" class="replay" on:click=move |_| s.film.set(true)>
                <icon::Icon name="play" />
                "ดูคลิปแนะนำเกม"
            </button>
            <p class="fine">
                "โหมดเร่งและวาร์ปเป็นเรื่องสมมติ ในเกมจะบอกทุกจุดที่จำลองหรือแต่งขึ้น "
                <button type="button" class="link" on:click=move |_| s.panel.set(Some(Panel::Help))>"ดูว่าอะไรจริงอะไรสมมติ"</button>
            </p>
        </main>
    }
}

/// เบราว์เซอร์เปิดเต็มจอได้หรือไม่ (iPhone ทำไม่ได้)
pub fn can_fill() -> bool {
    engine::window().document().is_some_and(|d| d.fullscreen_enabled())
}

pub fn fill_screen() {
    let Some(d) = engine::window().document() else { return };
    if d.fullscreen_element().is_some() {
        d.exit_fullscreen();
    } else if let Some(root) = d.document_element() {
        let _ = root.request_fullscreen();
    }
}

/// ย่อหน้าแรกของหัวข้อเป็นข้อความล้วน
fn lead(slug: &str) -> String {
    library().topic(slug).map(|t| plain(&t.lead)).unwrap_or_default()
}

/// หัวข้อที่อ่านได้จากสถานที่นี้ ตัวแรกคือเรื่องของสถานที่เอง
fn topics_of(p: &'static Place) -> Vec<&'static te_content::Topic> {
    unlocks(p).filter_map(|s| library().topic(s)).collect()
}

pub fn title_of(p: &'static Place) -> String {
    name_of(p)
}
