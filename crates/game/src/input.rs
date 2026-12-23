//! แป้นพิมพ์ เมาส์ และนิ้ว ใช้ตำแหน่งปุ่ม (code) จึงเล่นได้ทั้งแป้นไทยและอังกฤษ

use crate::engine::{self, Act};
use glam::{DVec2, Vec2, vec2};
use std::collections::HashSet;
use tg_sim::ship::Controls;
use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::{
    AddEventListenerOptions, Element, HtmlCanvasElement, KeyboardEvent, MouseEvent, PointerEvent, WheelEvent,
};

/// ระยะลากที่ให้เลี้ยวเต็มที่ (พิกเซล CSS) นิ้วโป้งไปได้สั้นกว่าเมาส์
const MOUSE: f32 = 130.0;
const THUMB: f32 = 84.0;

#[derive(Default)]
pub struct Input {
    keys: HashSet<String>,
    /// นิ้วหรือเมาส์ที่กำลังบังคับเลี้ยว (id, จุดเริ่ม, จุดปัจจุบัน)
    stick: Option<(i32, Vec2, Vec2)>,
    /// นิ้วที่สองหรือปุ่มขวา: หมุนกล้องรอบยาน
    look: Option<(i32, Vec2)>,
    turned: Vec2,
    reach: f32,
    /// ปุ่มเร่งพิเศษบนจอสัมผัส
    pub boost: bool,
    pub invert: bool,
    pub sense: f64,
}

impl Input {
    fn down(&self, code: &str) -> bool {
        self.keys.contains(code)
    }

    pub fn release(&mut self) {
        self.keys.clear();
        self.stick = None;
        self.look = None;
        self.boost = false;
    }

    /// จุดเริ่มและจุดปัจจุบันของคันบังคับเสมือน
    pub fn stick(&self) -> Option<(Vec2, Vec2)> {
        self.stick.map(|s| (s.1, s.1 + (s.2 - s.1).clamp_length_max(self.reach)))
    }

    /// มุมที่ลากกล้องไปตั้งแต่ครั้งก่อน (พิกเซล)
    pub fn take_look(&mut self) -> Vec2 {
        std::mem::take(&mut self.turned)
    }

    pub fn controls(&mut self) -> Controls {
        let axis = |plus: &[&str], minus: &[&str]| {
            let any = |k: &[&str]| k.iter().any(|c| self.down(c)) as i32 as f64;
            any(plus) - any(minus)
        };
        let mut yaw = axis(&["KeyD", "ArrowRight"], &["KeyA", "ArrowLeft"]);
        let mut pitch = axis(&["ArrowUp"], &["ArrowDown"]);
        if let Some((_, from, to)) = self.stick {
            let d = ((to - from) / self.reach).as_dvec2();
            let r = d.length();
            if r > 0.05 {
                // นุ่มตรงกลาง เต็มแรงที่ขอบ
                let k = ((r - 0.05) / 0.95 * self.sense).min(1.0).powf(1.5);
                let d: DVec2 = d / r * k;
                yaw += d.x;
                pitch -= d.y;
            }
        }
        if self.invert {
            pitch = -pitch;
        }
        Controls {
            pitch: pitch.clamp(-1.0, 1.0),
            yaw: yaw.clamp(-1.0, 1.0),
            roll: axis(&["KeyE"], &["KeyQ"]),
            throttle: axis(&["KeyW"], &["KeyS"]) * 0.7,
            boost: self.boost || self.down("ShiftLeft") || self.down("ShiftRight"),
        }
    }
}

pub fn on<E: JsCast + 'static>(target: &web_sys::EventTarget, name: &str, f: impl Fn(E) + 'static) {
    let c = Closure::<dyn Fn(web_sys::Event)>::new(move |e: web_sys::Event| f(e.unchecked_into()));
    let opts = AddEventListenerOptions::new();
    opts.set_passive(false);
    let _ =
        target.add_event_listener_with_callback_and_add_event_listener_options(name, c.as_ref().unchecked_ref(), &opts);
    c.forget();
}

fn at(e: &MouseEvent) -> Vec2 {
    vec2(e.client_x() as f32, e.client_y() as f32)
}

/// ปุ่มคำสั่งหนึ่งครั้งต่อการกด
fn act(code: &str) -> Option<Act> {
    Some(match code {
        "Space" => Act::Scan,
        "KeyF" => Act::Go,
        "KeyC" => Act::Cruise,
        "KeyZ" => Act::Assist,
        "KeyV" => Act::View,
        "KeyX" => Act::Stop,
        "KeyM" => Act::Map,
        "KeyL" => Act::Log,
        "KeyT" => Act::Time,
        "KeyH" => Act::Help,
        "KeyO" => Act::Options,
        "KeyG" => Act::Hangar,
        "KeyN" => Act::Mute,
        "KeyP" => Act::Fps,
        "KeyR" => Act::Next,
        "Escape" => Act::Close,
        _ => return None,
    })
}

pub fn listen(canvas: &HtmlCanvasElement) {
    let Some(window) = web_sys::window() else { return };
    let c = canvas.clone();
    on(canvas, "pointerdown", move |e: PointerEvent| {
        let _ = c.set_pointer_capture(e.pointer_id());
        // ให้แป้นพิมพ์กลับมาบังคับยานหลังคลิกช่องหรือปุ่มอื่น
        let _ = c.focus();
        engine::with(|g| {
            let show = g.show.is_some();
            let finger = e.pointer_type() == "touch";
            let i = &mut g.input;
            if show || e.button() == 2 || i.stick.is_some() {
                i.look = Some((e.pointer_id(), at(&e)));
            } else {
                i.reach = if finger { THUMB } else { MOUSE };
                i.stick = Some((e.pointer_id(), at(&e), at(&e)));
            }
        });
    });
    on(canvas, "pointermove", |e: PointerEvent| {
        engine::with(|g| {
            let (id, p) = (e.pointer_id(), at(&e));
            let i = &mut g.input;
            if let Some(s) = i.stick.as_mut().filter(|s| s.0 == id) {
                s.2 = p;
            }
            if let Some(l) = i.look.as_mut().filter(|l| l.0 == id) {
                i.turned += p - l.1;
                l.1 = p;
            }
        });
    });
    for name in ["pointerup", "pointercancel", "lostpointercapture"] {
        on(canvas, name, |e: PointerEvent| {
            engine::with(|g| {
                let (i, id) = (&mut g.input, e.pointer_id());
                // แตะแล้วยกโดยไม่ลาก: เลือกดาวตรงนั้นเป็นเป้า
                let tap = i.stick.filter(|s| s.0 == id && s.1.distance(s.2) < 9.0).map(|s| s.1);
                i.stick = i.stick.filter(|s| s.0 != id);
                i.look = i.look.filter(|l| l.0 != id);
                if let Some(p) = tap.filter(|_| e.type_() == "pointerup" && e.pointer_type() == "touch") {
                    g.tap(p);
                }
            });
        });
    }
    on(canvas, "contextmenu", |e: MouseEvent| e.prevent_default());
    on(canvas, "wheel", |e: WheelEvent| {
        e.prevent_default();
        let lines = if e.delta_mode() == 1 { 33.0 } else { 1.0 };
        let d = (-e.delta_y() * lines / 100.0).clamp(-2.0, 2.0);
        // คันเร่งขยับทีละ 5% ต่อหนึ่งรอยล้อ
        engine::with(|g| g.nudge(d * 0.05));
    });
    on(&window, "keydown", |e: KeyboardEvent| {
        if e.ctrl_key() || e.alt_key() || e.meta_key() {
            return;
        }
        let code = e.code();
        let tag = e.target().and_then(|t| t.dyn_into::<Element>().ok()).map(|t| t.tag_name()).unwrap_or_default();
        let typing = matches!(tag.as_str(), "INPUT" | "SELECT" | "TEXTAREA");
        let pressing = matches!(tag.as_str(), "BUTTON" | "A" | "SUMMARY") && matches!(code.as_str(), "Space" | "Enter");
        if code != "Escape" && (typing || pressing) {
            return;
        }
        let flying = engine::with(|g| g.flying()).unwrap_or(false);
        if flying && matches!(code.as_str(), "Space" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight") {
            e.prevent_default();
        }
        engine::with(|g| {
            if flying {
                g.input.keys.insert(code.clone());
            }
            if !e.repeat()
                && let Some(a) = act(&code)
            {
                g.act(a);
            }
        });
    });
    on(&window, "keyup", |e: KeyboardEvent| {
        engine::with(|g| g.input.keys.remove(&e.code()));
    });
    on(&window, "blur", |_: web_sys::Event| {
        engine::with(|g| g.input.release());
    });
}
