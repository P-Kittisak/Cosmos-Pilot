//! วงรอบของเกม: รับคำสั่ง เดินโลก วาดภาพ และส่งค่าหน้าปัดให้หน้าจอ

use crate::audio::Audio;
use crate::gl::Renderer;
use crate::input::{self, Input, on};
use crate::stage::{Cam, Paint, Stage};
use crate::store;
use crate::tags::Tags;
use glam::{DQuat, DVec3, Vec2, vec2};
use std::cell::RefCell;
use std::rc::Rc;
use te_scenes::kepler::thai_date;
use tg_sim::bodies::{AU, Kind};
use tg_sim::hazard::Alarm;
use tg_sim::pace::Pace;
use tg_sim::places::{Place, SOLAR, place};
use tg_sim::progress::Progress;
use tg_sim::screen;
use tg_sim::skins::{SKINS, worn};
use tg_sim::text;
use tg_sim::world::{Event, SPOOL, World};
use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::{HtmlCanvasElement, HtmlElement};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Scan,
    Go,
    Cruise,
    Assist,
    View,
    Stop,
    Next,
    Mute,
    Fps,
    // แผงที่หน้าจอเป็นคนเปิด
    Map,
    Log,
    Time,
    Help,
    Options,
    Hangar,
    Close,
}

/// สิ่งที่ส่งออกไปให้หน้าจอหลังจบเฟรม
#[derive(Clone, Debug)]
pub enum Out {
    Hud(Box<Hud>),
    Panel(Act),
    World(Event),
    Say(String),
    /// การ์ดจอวาดเกมนี้ไม่ได้
    Broken(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub slug: &'static str,
    pub name: String,
    pub dist: String,
    pub eta: Option<String>,
    pub known: bool,
    /// ชื่อดาวแม่ที่บังแดดอยู่
    pub shade: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Hud {
    pub speed: String,
    pub throttle: i32,
    pub cruise: bool,
    pub cruise_only: bool,
    /// เร่งเต็มที่แล้วแต่ด้วยความเร็วธรรมดายังอีกนานกว่าจะถึงดาวใกล้สุด
    pub slow: bool,
    pub assist: bool,
    pub pilot: bool,
    pub chase: bool,
    pub hull: i32,
    pub temp: i32,
    pub dose: f64,
    pub alarm: &'static str,
    pub danger: bool,
    pub target: Option<Target>,
    pub place: String,
    pub date: String,
    pub time: String,
    pub rate: f64,
    /// เวลาบนยานเทียบกับไกลๆ (%)
    pub clock: f64,
    pub ahead: f64,
    pub scan: Option<i32>,
    /// มีดวงที่ยังไม่เคยสแกนอยู่ในระยะ
    pub fresh: bool,
    /// ชื่อที่หมายของวาร์ป และเข้าอุโมงค์แล้วหรือยัง
    pub warp: Option<(String, bool)>,
    pub dead: bool,
    pub mission: (usize, usize),
    pub seconds: f64,
    pub paused: bool,
    /// ภาพต่อวินาที และความละเอียดเป็นเปอร์เซ็นต์
    pub fps: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub volume: f32,
    pub invert: bool,
    pub sense: f64,
    pub tags: bool,
    /// เพดานความละเอียด 0 อัตโนมัติ 1 ประหยัด 2 คมสุด
    pub quality: u8,
    pub chase: bool,
    /// วาดทุกกี่รอบจอ
    pub every: u8,
    /// แสดงอัตราภาพ
    pub fps: bool,
    /// สกินยานที่เลือกไว้
    pub skin: u8,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            volume: 0.6,
            invert: false,
            sense: 1.0,
            tags: true,
            quality: 0,
            chase: false,
            every: 1,
            fps: false,
            skin: 0,
        }
    }
}

pub struct Engine {
    canvas: HtmlCanvasElement,
    gl: Renderer,
    stage: Stage,
    tags: Tags,
    pub world: World,
    pub input: Input,
    audio: Option<Audio>,
    pub options: Options,
    /// หน้าแรกยังเปิดอยู่
    pub title: bool,
    /// มีแผงบังจออยู่
    pub covered: bool,
    /// สกินที่กำลังดูอยู่ในโรงเก็บยาน
    pub show: Option<usize>,
    /// คลิปแนะนำกำลังเล่นบังทั้งจอ ไม่ต้องวาดฉาก
    cinema: bool,
    calm: bool,
    // กล้องนอกยาน
    follow: DQuat,
    orbit: Vec2,
    /// มุมหมุนดูยานในโรงเก็บ
    spin: Vec2,
    wide: f32,
    time: f32,
    last: f64,
    pub pace: Pace,
    /// เล่นด้วยนิ้ว
    touch: bool,
    /// ช่วงระหว่างรอบจอที่วัดก่อนเริ่มวาดต่อเนื่อง
    gaps: Vec<f32>,
    round: u32,
    beat: f64,
    told: f64,
    saved: f64,
    pinged: i32,
    lost: bool,
    /// shader พร้อมวาดแล้ว
    ready: bool,
    out: Vec<Out>,
}

/// จำนวนรอบจอที่ใช้วัดความถี่
const WARM: usize = 24;
/// มุมแรกที่เห็นยานในโรงเก็บ เฉียงจากด้านหน้า
const SPIN: Vec2 = vec2(2.35, 0.34);

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

pub fn with<R>(f: impl FnOnce(&mut Engine) -> R) -> Option<R> {
    ENGINE.with(|e| e.try_borrow_mut().ok().and_then(|mut e| e.as_mut().map(f)))
}

pub fn window() -> web_sys::Window {
    web_sys::window().expect("รันในเบราว์เซอร์เท่านั้น")
}

/// ชื่อไทยของสถานที่
pub fn name_of(p: &Place) -> String {
    if !p.name.is_empty() {
        return p.name.to_string();
    }
    te_content::library().topic(p.slug).map_or_else(|| p.slug.to_string(), |t| t.th.clone())
}

pub fn body_name(slug: &str) -> String {
    match (place(slug), slug.strip_prefix("trappist-1")) {
        (_, Some(x)) => format!("TRAPPIST-1{x}"),
        (Some(_), _) if slug == "exoplanets" => "ดาว TRAPPIST-1".into(),
        (Some(p), _) => name_of(p),
        _ => slug.to_string(),
    }
}

/// วันจูเลียนของเวลานี้
fn now_jd() -> f64 {
    js_sys::Date::now() / 86_400_000.0 + 2_440_587.5
}

pub fn start(
    canvas: HtmlCanvasElement,
    overlay: HtmlElement,
    touch: bool,
    out: impl Fn(Out) + 'static,
) -> Result<(), String> {
    let gl = Renderer::new(&canvas, "")?;
    let options = store::options();
    let world = World::resume(now_jd(), store::progress());
    let calm = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|m| m.matches());
    let mut engine = Engine {
        gl,
        stage: Stage::new(),
        tags: Tags::new(overlay),
        follow: world.ship.att,
        world,
        input: Input::default(),
        audio: None,
        options,
        title: true,
        covered: false,
        show: None,
        cinema: false,
        calm,
        orbit: Vec2::ZERO,
        spin: SPIN,
        wide: 1.0,
        time: 0.0,
        last: 0.0,
        pace: Pace::default(),
        gaps: vec![],
        round: 0,
        beat: 0.0,
        told: 0.0,
        saved: 0.0,
        pinged: 0,
        lost: false,
        ready: false,
        touch,
        out: vec![],
        canvas: canvas.clone(),
    };
    engine.pace.set(options.quality, options.every.into());
    engine.set_options(options);
    if touch && options.quality == 0 {
        // การ์ดจอมือถือเริ่มที่เบาไว้ก่อน แล้วค่อยเพิ่มเองเมื่อเห็นว่าไหว
        engine.pace.scale = 0.75;
    }
    ENGINE.with(|e| *e.borrow_mut() = Some(engine));
    input::listen(&canvas);
    on(&canvas, "webglcontextlost", |e: web_sys::Event| {
        e.prevent_default();
        with(|g| g.lost = true);
    });
    // การ์ดจอคืน context ให้แล้วต้องสร้างทุกอย่างใหม่ บันทึกแล้วเปิดหน้าใหม่ง่ายและแน่นอนที่สุด
    on(&canvas, "webglcontextrestored", |_: web_sys::Event| {
        with(|g| g.save());
        let _ = window().location().reload();
    });
    for name in ["pagehide", "visibilitychange"] {
        let target: web_sys::EventTarget =
            if name == "pagehide" { window().into() } else { window().document().expect("มี document").into() };
        on(&target, name, |_: web_sys::Event| {
            with(|g| {
                g.save();
                // สลับไปแอปอื่นแล้วเสียงเครื่องยนต์ต้องเงียบ
                if let Some(a) = &g.audio {
                    if g.cinema || window().document().is_some_and(|d| d.hidden()) { a.sleep() } else { a.wake() }
                }
            });
        });
    }
    run(out);
    Ok(())
}

fn run(out: impl Fn(Out) + 'static) {
    type Tick = Closure<dyn FnMut(f64)>;
    let slot: Rc<RefCell<Option<Tick>>> = Rc::default();
    let next = slot.clone();
    let tick = move |now: f64| {
        // ส่งข่าวหลังคืนเครื่องแล้ว หน้าจอจึงสั่งกลับมาได้ทันที
        for o in with(|e| e.tick(now)).unwrap_or_default() {
            out(o);
        }
        if let Some(f) = next.borrow().as_ref() {
            let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
        }
    };
    *slot.borrow_mut() = Some(Closure::new(tick));
    if let Some(f) = slot.borrow().as_ref() {
        let _ = window().request_animation_frame(f.as_ref().unchecked_ref());
    }
}

impl Engine {
    /// ผู้เล่นกำลังบังคับยานอยู่
    pub fn flying(&self) -> bool {
        !self.title && !self.covered
    }

    /// เปิดแผงแล้วเกมหยุดรอ ยกเว้นกำลังบินอัตโนมัติหรือวาร์ปซึ่งปลอดภัย
    fn paused(&self) -> bool {
        self.title
            || self.covered
                && self.world.warp.is_none()
                && (self.world.pilot.is_none() || self.world.status.alarm != Alarm::None)
    }

    pub fn begin(&mut self) {
        self.title = false;
        self.told = 0.0;
        self.sound();
    }

    /// เริ่มเสียงเมื่อผู้เล่นคลิกแล้ว
    pub fn sound(&mut self) {
        if self.audio.is_none() {
            self.audio = Audio::new(self.options.volume);
        }
        if let Some(a) = &self.audio {
            a.wake();
        }
    }

    pub fn set_options(&mut self, o: Options) {
        if (o.quality, o.every) != (self.options.quality, self.options.every) {
            self.pace.set(o.quality, o.every.into());
        }
        self.options = o;
        self.input.invert = o.invert;
        self.input.sense = o.sense;
        if let Some(a) = &mut self.audio {
            a.set_volume(o.volume);
        }
        store::keep_options(&o);
    }

    pub fn cover(&mut self, on: bool) {
        self.covered = on;
        self.told = 0.0;
        if on {
            self.input.release();
        }
    }

    /// เปิดหรือปิดโรงเก็บยาน `skin` คือแบบที่กำลังลองดู
    pub fn showcase(&mut self, skin: Option<usize>) {
        if self.show.is_none() {
            self.spin = SPIN;
        }
        self.show = skin;
    }

    /// เริ่มหรือจบคลิปแนะนำ เสียงในเกมเงียบระหว่างนั้น
    pub fn cinema(&mut self, on: bool) {
        self.cinema = on;
        self.input.release();
        if let Some(a) = &self.audio {
            if on { a.sleep() } else { a.wake() }
        }
    }

    pub fn save(&self) {
        store::keep_progress(&self.world.progress);
    }

    /// ลบความคืบหน้าแล้วเริ่มใหม่เหนือโลก
    pub fn restart(&mut self) {
        self.world = World::resume(now_jd(), Progress::default());
        self.follow = self.world.ship.att;
        self.save();
    }

    /// เลื่อนคันเร่งทันที (ล้อเมาส์หรือแถบบนจอ)
    pub fn nudge(&mut self, d: f64) {
        self.set_throttle(self.world.ship.throttle + d);
    }

    pub fn set_throttle(&mut self, v: f64) {
        if self.flying() && !self.world.dead() {
            self.world.stop_pilot();
            // ดีดเข้าศูนย์ให้หยุดได้ง่าย
            let v = if v.abs() < 0.02 { 0.0 } else { v };
            self.world.ship.throttle = v.clamp(-0.25, 1.0);
        }
    }

    pub fn go(&mut self, slug: &str) {
        let r = self.world.go(slug);
        self.tell(r);
    }

    /// เล็งเป้าในระบบเดียวกัน
    pub fn aim(&mut self, slug: &str) {
        if let Some(i) = self.world.sys.find(slug) {
            self.world.target = Some(i);
            self.told = 0.0;
        }
    }

    /// แตะบนฉาก: เล็งดาวที่อยู่ใต้นิ้ว
    pub fn tap(&mut self, p: Vec2) {
        if self.flying()
            && let Some(slug) = self.tags.hit(p)
        {
            self.aim(slug);
            self.tell(Ok(()));
        }
    }

    fn tell(&mut self, r: Result<(), &'static str>) {
        self.told = 0.0;
        match r {
            Err(e) => self.out.push(Out::Say(e.into())),
            Ok(()) => {
                if let Some(a) = &self.audio {
                    a.click();
                }
            }
        }
    }

    pub fn act(&mut self, a: Act) {
        let panel = matches!(a, Act::Map | Act::Log | Act::Time | Act::Help | Act::Options | Act::Hangar | Act::Close);
        if panel {
            self.out.push(Out::Panel(a));
            return;
        }
        if matches!(a, Act::Mute | Act::Fps) {
            self.out.push(Out::Panel(a));
            return;
        }
        if !self.flying() {
            return;
        }
        self.sound();
        let w = &mut self.world;
        let r = match a {
            Act::Scan => w.start_scan(),
            Act::Go if w.warp.is_some() => {
                w.cancel_warp();
                Ok(())
            }
            Act::Go if w.pilot.is_some() => {
                w.stop_pilot();
                Ok(())
            }
            Act::Go => w.engage(),
            Act::Cruise if w.can_cruise_only() => Err("ที่นี่กว้างเกินไป ใช้ได้แต่โหมดเร่ง"),
            Act::Cruise => {
                let on = !w.ship.cruise;
                w.set_cruise(on);
                if !on {
                    w.stop_pilot();
                }
                Ok(())
            }
            Act::Assist if w.can_cruise_only() => Err("ที่นี่ใช้ได้แต่โหมดเร่ง"),
            Act::Assist => {
                let on = !w.ship.assist;
                w.set_assist(on);
                Ok(())
            }
            Act::View => {
                self.options.chase = !self.options.chase;
                self.orbit = Vec2::ZERO;
                store::keep_options(&self.options);
                Ok(())
            }
            Act::Stop => {
                w.stop_pilot();
                w.ship.throttle = 0.0;
                Ok(())
            }
            Act::Next => {
                self.next_target();
                Ok(())
            }
            _ => Ok(()),
        };
        self.tell(r);
    }

    /// เลื่อนไปเป้าถัดไปที่ใกล้ขึ้นไปตามลำดับ
    fn next_target(&mut self) {
        let w = &mut self.world;
        let mut near: Vec<(f64, usize)> = (0..w.sys.bodies.len()).map(|i| (w.offset(i).length(), i)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(8);
        let now = w.target.and_then(|t| near.iter().position(|n| n.1 == t));
        w.target = Some(near[now.map_or(0, |i| (i + 1) % near.len())].1);
    }

    /// รอบจอนี้ต้องวาดหรือไม่
    fn due(&mut self, now: f64) -> bool {
        let gap = ((now - self.beat) / 1000.0) as f32;
        self.beat = now;
        self.round = self.round.wrapping_add(1);
        // วาดภาพแรกเพื่อเริ่มโหลดทุกอย่าง แล้วพักสั้นๆ เพื่อวัดความถี่จอโดยไม่มีงานวาดมารบกวน
        if self.gaps.len() < WARM {
            if self.round > 2 {
                self.gaps.push(gap);
            }
            if self.gaps.len() == WARM {
                self.pace.learn(self.gaps.clone());
            }
            return self.round == 1;
        }
        self.round.is_multiple_of(self.pace.every())
    }

    fn tick(&mut self, now: f64) -> Vec<Out> {
        if !self.ready && !self.lost {
            // การ์ดจอคอมไพล์อยู่เบื้องหลัง หน้าแรกและคลิปแนะนำจึงใช้งานได้ทันที
            if !self.gl.compiled() {
                return std::mem::take(&mut self.out);
            }
            self.ready = true;
            if let Err(e) = self.gl.verify() {
                self.lost = true;
                self.out.push(Out::Broken(e));
            }
        }
        if !self.due(now) {
            return std::mem::take(&mut self.out);
        }
        // วาดภาพแรกไว้หนึ่งภาพเพื่อเริ่มโหลดผิวดาว จากนั้นยกเครื่องให้คลิปจนจบ
        if self.cinema && self.time > 0.0 {
            self.last = now;
            return std::mem::take(&mut self.out);
        }
        let real = ((now - self.last) / 1000.0).max(0.0) as f32;
        self.last = now;
        let dt = real.min(0.1);
        self.time += dt;
        let (w, h) = (self.canvas.client_width() as f32, self.canvas.client_height() as f32);
        if w < 2.0 || h < 2.0 || self.lost {
            return std::mem::take(&mut self.out);
        }
        let paused = self.paused();
        if !paused {
            let c = self.input.controls();
            if c.throttle != 0.0 && self.world.pilot.is_some() {
                self.world.stop_pilot();
            }
            self.world.step(f64::from(dt), &c);
        }
        self.hear(paused);
        self.pace.frame(real);
        let scale = self.pace.scale;
        let dpr = (window().device_pixel_ratio() as f32).min(2.0) * scale;
        let size = ((w * dpr) as u32, (h * dpr) as u32);
        if (self.canvas.width(), self.canvas.height()) != size {
            self.canvas.set_width(size.0);
            self.canvas.set_height(size.1);
        }
        let cam = self.camera(vec2(w, h), dt);
        let p = Paint {
            size: (size.0 as i32, size.1 as i32),
            time: self.time,
            dt: if paused { 0.0 } else { dt },
            quality: scale,
            rich: match self.options.quality {
                1 => 0,
                3 => 2,
                // มือถือที่ปรับเองอยู่ใช้ผิวแบบเบา
                0 if self.touch => 0,
                _ => 1,
            },
            look: SKINS[self.show.unwrap_or_else(|| worn(self.options.skin.into(), &self.world.progress))].look,
            show: self.show.is_some(),
        };
        if self.stage.paint(&self.world, &cam, &mut self.gl, &p) {
            self.pace.fresh();
        }

        let show =
            !self.title && self.show.is_none() && self.world.warp.is_none_or(|x| !x.in_tunnel()) && !self.world.dead();
        self.tags.draw(&self.world, &cam, vec2(w, h), show, self.options.tags, self.input.stick(), now);

        for e in self.world.take_events() {
            self.react(&e);
            self.out.push(Out::World(e));
            self.told = 0.0;
        }
        if now - self.saved > 15_000.0 {
            self.saved = now;
            if !self.title {
                self.save();
            }
        }
        if now - self.told > 120.0 {
            self.told = now;
            let hud = self.hud(paused);
            self.out.push(Out::Hud(Box::new(hud)));
        }
        std::mem::take(&mut self.out)
    }

    fn camera(&mut self, size: Vec2, dt: f32) -> Cam {
        let w = &self.world;
        let aspect = size.x / size.y;
        let spool = w.warp.map_or(0.0, |x| (x.t / SPOOL).min(1.0) as f32);
        let want = 1.0 + if self.calm { 0.0 } else { 0.45 * spool.powi(3) };
        self.wide += (want - self.wide) * (1.0 - (-dt * 9.0).exp());
        // จอตั้งต้องเปิดมุมมองให้กว้างขึ้น
        let y = (30f32.to_radians().tan()).max(0.4 / aspect).min(0.95) * self.wide;
        let tan = vec2(y * aspect, y);
        let look = self.input.take_look();
        if self.show.is_some() {
            return self.hangar(size, vec2(y * aspect, y), look, dt);
        }
        let chase = self.options.chase || self.title;
        if !chase {
            let shake = if w.status.alarm != Alarm::None && !self.calm { 0.0025 } else { 0.0 };
            let t = f64::from(self.time);
            let j = DQuat::from_euler(glam::EulerRot::XYZ, shake * (t * 61.0).sin(), shake * (t * 47.0).cos(), 0.0);
            self.follow = w.ship.att;
            return Cam { rot: w.ship.att * j, off: DVec3::ZERO, tan, chase };
        }
        self.orbit += look * 0.006;
        self.orbit.y = self.orbit.y.clamp(-1.4, 1.4);
        if w.ship.spin.length() > 0.12 || w.pilot.is_some() {
            self.orbit *= (-dt * 1.1).exp();
        }
        // หน้าแรก: เห็นยานกับโลกอยู่ทางขวา ส่ายช้าๆ
        let sway = if self.calm { 0.0 } else { 0.07 * (self.time * 0.09).sin() };
        let still = if aspect > 1.0 { vec2(-0.42, 0.1) } else { vec2(-0.12, 0.4) };
        let orbit = if self.title { still + vec2(sway, sway * 0.4) } else { self.orbit };
        self.follow = self.follow.slerp(w.ship.att, f64::from(1.0 - (-dt * 6.0).exp())).normalize();
        let turn = DQuat::from_rotation_y(f64::from(-orbit.x)) * DQuat::from_rotation_x(f64::from(-orbit.y));
        let away = if aspect < 0.8 { 1.5 } else { 1.0 } * if self.title { 1.25 } else { 1.0 };
        let base = self.follow * turn;
        // กล้องอยู่สูงกว่ายานเล็กน้อยเพื่อไม่ให้ตัวยานบังเป้า
        let side = if self.title && aspect > 1.0 {
            -26.0
        } else if aspect < 0.8 {
            2.0
        } else {
            7.0
        };
        let off = base * glam::dvec3(side, 15.0, 66.0) * away / 1000.0;
        Cam { rot: base, off, tan, chase }
    }

    /// กล้องหมุนรอบยาน เลื่อนยานออกจากใต้แผงเลือกสกิน
    fn hangar(&mut self, size: Vec2, tan: Vec2, look: Vec2, dt: f32) -> Cam {
        if look == Vec2::ZERO && !self.calm {
            self.spin.x += dt * 0.16;
        }
        self.spin -= look * vec2(0.008, -0.006);
        self.spin.y = self.spin.y.clamp(-1.3, 1.3);
        // เลนส์แคบกว่าตอนบิน ยานจึงไม่บิดเมื่อหมุนมาใกล้กล้อง
        let tan = tan * 0.55;
        // ส่วนของจอที่แผงบังอยู่ (style.css .bay)
        let hidden = Vec2::from(screen::bay(size.x, size.y));
        let room = tan * (1.0 - hidden);
        let away = 25.5 / room.x.min(room.y * 1.5);
        let turn = DQuat::from_rotation_y(self.spin.x.into()) * DQuat::from_rotation_x((-self.spin.y).into());
        let rot = self.world.ship.att * turn;
        let shift = vec2(hidden.x, -hidden.y) * tan * away;
        let mid = self.world.ship.att * DVec3::Z * -4.0;
        let off = (rot * glam::dvec3(shift.x.into(), shift.y.into(), away.into()) + mid) / 1000.0;
        Cam { rot, off, tan, chase: true }
    }

    fn hear(&mut self, paused: bool) {
        let w = &self.world;
        let ping = w.scan.map_or(0, |s| 1 + (s.1 * 7.0) as i32);
        let warp = w.warp.map_or(0.0, |x| (x.t / SPOOL).min(1.0) as f32);
        let power = w.ship.throttle.abs() as f32;
        let alarm = w.status.alarm != Alarm::None && !w.dead();
        if let Some(a) = &mut self.audio {
            if ping != self.pinged && ping > 0 {
                a.ping(ping as f32 / 8.0);
            }
            a.update(power, warp, alarm, paused);
        }
        self.pinged = ping;
    }

    fn react(&mut self, e: &Event) {
        if let Some(a) = &self.audio {
            match e {
                Event::Found { new: true, .. } => a.found(),
                Event::MissionDone(_) => a.mission(),
                Event::StepDone | Event::Arrived(_) => a.click(),
                Event::Lost(_) => a.lost(),
                _ => {}
            }
        }
        if matches!(e, Event::Found { .. } | Event::StepDone | Event::MissionDone(_) | Event::Arrived(_)) {
            self.save();
        }
    }

    fn hud(&self, paused: bool) -> Hud {
        let w = &self.world;
        let s = &w.status;
        // ใกล้เมื่อเทียบกับขนาดของดาว ไม่ใช่ดวงจันทร์จิ๋วที่บังเอิญอยู่ใกล้กว่า
        let ratio = |i: usize| w.sys.clearance(i, w.offset(i)) / w.sys.bodies[i].radius;
        let near = (0..w.sys.bodies.len()).min_by(|a, b| ratio(*a).total_cmp(&ratio(*b))).unwrap_or(0);
        let near = w.target.filter(|t| ratio(*t) < 8.0).unwrap_or(near);
        let b = &w.sys.bodies[near];
        let clear = w.sys.clearance(near, w.offset(near));
        let mut here = body_name(b.slug);
        if here.starts_with(|c: char| c.is_ascii()) {
            here.insert(0, ' ');
        }
        let close = clear < b.radius * 40.0 || w.at != SOLAR;
        let place = match b.kind {
            _ if !close => "กลางอวกาศระหว่างดาว".to_string(),
            Kind::Haze | Kind::Shell if w.offset(near).length() < b.radius => format!("ใน{here}"),
            _ => format!("ใกล้{here} ห่างผิว {}", text::distance(clear)),
        };
        let target = w.target.map(|i| {
            let slug = w.sys.bodies[i].slug;
            Target {
                slug,
                name: body_name(slug),
                dist: text::distance(w.offset(i).length()),
                eta: w.eta().map(text::duration),
                known: w.progress.has(slug),
                shade: w.sys.shade(i, w.jd).map(|p| body_name(w.sys.bodies[p].slug)),
            }
        });
        Hud {
            speed: text::speed(if w.ship.vel.length() < 5e-4 { 0.0 } else { w.ship.vel.length() }),
            throttle: (w.ship.throttle * 100.0).round() as i32,
            cruise: w.ship.cruise,
            cruise_only: w.can_cruise_only(),
            slow: w.ship.assist && !w.ship.cruise && w.ship.throttle > 0.9 && clear > w.top_speed() * 600.0,
            assist: w.ship.assist,
            pilot: w.pilot.is_some(),
            chase: self.options.chase,
            hull: s.hull.ceil() as i32,
            temp: s.temp_k.round() as i32,
            dose: s.dose,
            alarm: s.alarm.text(),
            danger: s.alarm != Alarm::None,
            target,
            place,
            date: thai_date(w.jd),
            time: text::clock(w.jd),
            rate: w.rate,
            clock: (s.clock_rate * 1000.0).round() / 10.0,
            ahead: w.ahead.round(),
            scan: w.scan.map(|x| (x.1 * 100.0) as i32),
            fresh: w.scannable().is_some_and(|i| {
                let seen = |s: &str| w.progress.has(s);
                !seen(w.sys.bodies[i].slug) || w.moment.is_some_and(|m| !seen(m.slug))
            }),
            warp: w.warp.map(|x| (name_of(x.to), x.in_tunnel())),
            dead: w.dead(),
            mission: (w.progress.mission, w.progress.step),
            seconds: w.progress.seconds.round(),
            paused,
            fps: self.options.fps.then(|| (self.pace.fps().round() as i32, (self.pace.scale * 100.0).round() as i32)),
        }
    }

    /// ตำแหน่งดาวเคราะห์และยานสำหรับผังระบบสุริยะ (ชื่อย่อ, ชื่อ, x, y เป็น au)
    pub fn chart(&self) -> Vec<(&'static str, String, f64, f64)> {
        if self.world.at != SOLAR {
            return vec![];
        }
        let w = &self.world;
        let flat = |p: DVec3| (p.x / AU, p.z / AU);
        let mut v: Vec<_> = w
            .sys
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| te_scenes::kepler::PLANETS.iter().any(|p| p.0 == b.slug) || b.slug == "pluto")
            .map(|(i, b)| {
                let (x, y) = flat(w.sys.pos(i, w.jd));
                (b.slug, body_name(b.slug), x, y)
            })
            .collect();
        let (x, y) = flat(w.ship_pos());
        v.push(("", "ยานของคุณ".into(), x, y));
        v
    }

    /// ระยะจากยานถึงสถานที่ ถ้าอยู่ในระบบเดียวกัน
    pub fn distance_to(&self, slug: &str) -> Option<f64> {
        self.world.sys.find(slug).map(|i| self.world.offset(i).length())
    }
}

impl Engine {
    pub fn tag_slug(&self, n: usize) -> &'static str {
        self.tags.slug(n)
    }
}
