//! ป้ายชื่อดาว กรอบเป้าหมาย จุดเล็ง และคันบังคับเสมือน วางทับฉากทุกเฟรม

use crate::engine::{self, body_name};
use crate::input::on;
use crate::stage::Cam;
use glam::{DVec3, Vec2, vec2};
use tg_sim::bodies::{AU, Kind};
use tg_sim::places::{Group, place};
use tg_sim::screen;
use tg_sim::text;
use tg_sim::world::World;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

const MOST: usize = 14;

struct Tag {
    el: HtmlElement,
    name: HtmlElement,
    dist: HtmlElement,
    slug: &'static str,
    shown: bool,
}

pub struct Tags {
    pool: Vec<Tag>,
    frame: HtmlElement,
    arrow: HtmlElement,
    nose: HtmlElement,
    ring: HtmlElement,
    knob: HtmlElement,
    told: f64,
    /// ป้ายที่แสดงอยู่ (มุมบนซ้าย, มุมล่างขวา, กลางดาว, ชื่อย่อ) สำหรับการแตะ
    spots: Vec<(Vec2, Vec2, Vec2, &'static str)>,
}

fn element(tag: &str, class: &str, into: &HtmlElement) -> HtmlElement {
    let el: HtmlElement =
        engine::window().document().expect("มี document").create_element(tag).expect("ชื่อแท็กถูกต้อง").unchecked_into();
    el.set_class_name(class);
    let _ = into.append_child(&el);
    el
}

fn put(el: &HtmlElement, at: Option<Vec2>) {
    let s = el.style();
    let _ = match at {
        Some(p) => {
            let _ = s.set_property("visibility", "visible");
            s.set_property("transform", &format!("translate({:.1}px,{:.1}px)", p.x, p.y))
        }
        None => s.set_property("visibility", "hidden"),
    };
}

struct Spot {
    i: usize,
    rank: u8,
    at: Vec2,
    r: f32,
    dist: f64,
}

impl Tags {
    pub fn new(over: HtmlElement) -> Self {
        let pool = (0..MOST)
            .map(|n| {
                let el = element("button", "tag", &over);
                let _ = el.set_attribute("type", "button");
                let _ = el.set_attribute("tabindex", "-1");
                on(&el, "click", move |_: web_sys::Event| {
                    engine::with(|g| {
                        let slug = g.tag_slug(n);
                        g.aim(slug);
                    });
                });
                Tag { name: element("b", "", &el), dist: element("small", "", &el), el, slug: "", shown: false }
            })
            .collect();
        Self {
            pool,
            frame: element("div", "bracket", &over),
            arrow: element("div", "arrow", &over),
            nose: element("div", "nose", &over),
            ring: element("div", "stick", &over),
            knob: element("div", "knob", &over),
            told: 0.0,
            spots: Vec::new(),
        }
    }

    pub fn slug(&self, n: usize) -> &'static str {
        self.pool.get(n).map_or("", |t| t.slug)
    }

    /// ดาวที่นิ้วแตะโดน เผื่อระยะให้นิ้วใหญ่กว่าตัวหนังสือ
    pub fn hit(&self, p: Vec2) -> Option<&'static str> {
        let miss = |s: &(Vec2, Vec2, Vec2, &str)| (p - p.clamp(s.0, s.1)).length().min((p - s.2).length() - 8.0);
        let near = self.spots.iter().min_by(|a, b| miss(a).total_cmp(&miss(b)))?;
        (miss(near) < 18.0).then_some(near.3)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        w: &World,
        cam: &Cam,
        size: Vec2,
        show: bool,
        names: bool,
        stick: Option<(Vec2, Vec2)>,
        now: f64,
    ) {
        put(&self.ring, stick.filter(|_| show).map(|s| s.0));
        put(&self.knob, stick.filter(|_| show).map(|s| s.1));
        let px = |p: Vec2| vec2((p.x * 0.5 + 0.5) * size.x, (0.5 - p.y * 0.5) * size.y);
        put(&self.nose, cam.project(w.ship.fwd()).filter(|_| show).map(px));
        let per = size.y / (2.0 * cam.tan.y);
        let mut spots: Vec<Spot> = Vec::new();
        if show {
            for i in 0..w.sys.bodies.len() {
                let o = w.offset(i) + cam.off;
                let target = w.target == Some(i);
                let Some(rank) = rank(w, i, o, target) else { continue };
                if !target && !names {
                    continue;
                }
                let Some(q) = cam.project(-o).filter(|q| q.abs().max_element() < 1.0) else { continue };
                if !target && hidden(w, cam, i, o) {
                    continue;
                }
                let r = (w.sys.bodies[i].radius / o.length()) as f32 * per;
                spots.push(Spot { i, rank, at: px(q), r, dist: w.offset(i).length() });
            }
        }
        spots.sort_by(|a, b| a.rank.cmp(&b.rank).then(a.dist.total_cmp(&b.dist)));

        let target = spots.first().filter(|s| s.rank == 0);
        put(&self.frame, target.map(|s| s.at));
        if let Some(s) = target {
            let side = (s.r * 2.3).clamp(30.0, (size.min_element() * 0.8).max(30.0));
            let _ = self.frame.style().set_property("--side", &format!("{side:.0}px"));
        }
        self.point(w, cam, size, show && target.is_none());

        // เหนือหน้าปัด ซึ่งบนจอแคบสูงกว่า
        let (top, floor) = screen::band(size.x, size.y);
        self.spots.clear();
        let mut used: Vec<(Vec2, Vec2)> = Vec::new();
        let mut n = 0;
        let refresh = now - self.told > 250.0;
        if refresh {
            self.told = now;
        }
        for s in spots {
            if n >= self.pool.len() {
                break;
            }
            let slug = w.sys.bodies[s.i].slug;
            if s.rank > 0 && s.r > size.y * 0.3 {
                continue;
            }
            let name = body_name(slug);
            let half = name.chars().filter(|c| !matches!(*c as u32, 0xE31 | 0xE34..=0xE3A | 0xE47..=0xE4E)).count()
                as f32
                * 4.2
                + 8.0;
            // ชื่อเป้าอยู่เหนือกรอบ ไม่ทับดาวและตัวยาน ชื่อดวงอื่นอยู่ใต้ดาว
            let at = if s.rank == 0 {
                let up = (s.r * 1.15).clamp(15.0, (size.min_element() * 0.4).max(15.0)) + 46.0;
                vec2(s.at.x, (s.at.y - up).clamp(top, floor))
            } else {
                vec2(s.at.x, (s.at.y + s.r + 6.0).min(floor))
            };
            let (a, b) = (at - vec2(half, 2.0), at + vec2(half, 38.0));
            if s.rank > 0 && used.iter().any(|u| a.x < u.1.x && b.x > u.0.x && a.y < u.1.y && b.y > u.0.y) {
                continue;
            }
            used.push((a, b));
            self.spots.push((a, b, s.at, slug));
            let t = &mut self.pool[n];
            n += 1;
            if t.slug != slug {
                t.slug = slug;
                t.name.set_text_content(Some(&name));
                let _ = t.el.set_attribute("aria-label", &format!("เล็ง{name}"));
            }
            if refresh || !t.shown {
                t.dist.set_text_content(Some(&text::distance(s.dist)));
                let _ = t.el.class_list().toggle_with_force("on", s.rank == 0);
                let _ = t.el.class_list().toggle_with_force("known", w.progress.has(slug));
            }
            t.shown = true;
            put(&t.el, Some(at));
        }
        for t in &mut self.pool[n..] {
            if t.shown {
                put(&t.el, None);
                t.shown = false;
            }
        }
    }

    /// ลูกศรที่ขอบจอชี้ไปหาเป้าที่อยู่นอกจอ
    fn point(&self, w: &World, cam: &Cam, size: Vec2, show: bool) {
        let dir = w
            .target
            .filter(|_| show)
            .map(|t| (cam.rot.inverse() * -(w.offset(t) + cam.off)).normalize_or(DVec3::NEG_Z));
        let Some(d) = dir else { return put(&self.arrow, None) };
        let v = vec2(d.x as f32, -d.y as f32).normalize_or(Vec2::NEG_Y);
        let half = size * vec2(0.42, 0.33);
        let k = (half.x / v.x.abs().max(1e-4)).min(half.y / v.y.abs().max(1e-4));
        put(&self.arrow, Some(size * vec2(0.5, 0.47) + v * k));
        let _ = self.arrow.style().set_property("--turn", &format!("{:.2}rad", v.y.atan2(v.x)));
    }
}

/// ลำดับความสำคัญของป้าย คืน None ถ้าไม่ควรแสดง
fn rank(w: &World, i: usize, o: DVec3, target: bool) -> Option<u8> {
    let b = &w.sys.bodies[i];
    if target {
        return Some(0);
    }
    if matches!(b.kind, Kind::Haze | Kind::Shell) {
        return None;
    }
    let d = o.length();
    let group = place(b.slug).map(|p| p.group);
    let here = &w.sys.bodies[w.ship.frame];
    let kin = b.parent.is_some_and(|p| p != 0 && (p == w.ship.frame || Some(p) == here.parent));
    if group == Some(Group::Planets) || w.sys.bodies.len() < 12 {
        Some(1)
    } else if kin {
        Some(2)
    } else {
        (d < 0.2 * AU && b.parent == Some(0)).then_some(3)
    }
}

/// มีดาวดวงอื่นบังอยู่หรือไม่
fn hidden(w: &World, cam: &Cam, i: usize, o: DVec3) -> bool {
    let d = o.length();
    let dir = -o / d;
    (0..w.sys.bodies.len()).filter(|&j| j != i && w.sys.bodies[j].solid()).any(|j| {
        let c = -(w.offset(j) + cam.off);
        let along = c.dot(dir);
        along > 0.0 && along < d && (c - dir * along).length() < w.sys.bodies[j].radius
    })
}
