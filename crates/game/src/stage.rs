//! แปลงโลกของเกมเป็นภาพ: ดาวแต่ละดวงเป็นชั้นของตัวเองในหน่วยรัศมีของมัน เรียงจากไกลมาใกล้

use crate::gl::{Craft, Renderer, Sky, View};
use glam::{DQuat, DVec3, Mat3, Quat, Vec2, Vec3, vec3};
use te_scenes::cloud::Rng;
use te_scenes::frame::{Frame, Rgb, WHITE, a, blackbody, mix, smooth};
use te_scenes::ship::Look;
use te_scenes::site::{Now, Site};
use te_scenes::{body, craft, ship};
use tg_sim::bodies::{AU, Kind};
use tg_sim::hazard;
use tg_sim::places::{Group, SOLAR, place};
use tg_sim::world::World;

const COMETS: [&str; 5] = ["comet", "halley", "borisov", "3i-atlas", "churyumov"];
const DUST: usize = 90;

/// กล้องของเฟรมนี้
#[derive(Clone, Copy)]
pub struct Cam {
    pub rot: DQuat,
    /// ตำแหน่งเทียบกับยาน (กม.)
    pub off: DVec3,
    /// แทนเจนต์ครึ่งมุมมอง
    pub tan: Vec2,
    pub chase: bool,
}

impl Cam {
    /// ทิศในโลกเป็นพิกัดจอ -1..1 คืน None ถ้าอยู่หลังกล้อง
    pub fn project(&self, dir: DVec3) -> Option<Vec2> {
        let d = (self.rot.inverse() * dir).normalize_or_zero().as_vec3();
        (d.z < -0.02).then(|| Vec2::new(d.x / (-d.z * self.tan.x), d.y / (-d.z * self.tan.y)))
    }
}

pub struct Paint {
    pub size: (i32, i32),
    pub time: f32,
    pub dt: f32,
    pub quality: f32,
    /// ความละเอียดของผิวและแสง 0 เบา 1 เต็ม 2 สูงสุด
    pub rich: u8,
    pub look: Look,
    /// กำลังดูยานในโรงเก็บ
    pub show: bool,
}

pub struct Stage {
    site: Option<Site>,
    at: &'static str,
    cockpit: Option<(Vec2, Look, Frame)>,
    motes: Vec<Vec3>,
}

/// ชั้นหนึ่งชั้นพร้อมระยะจากกล้อง (กม.)
struct Layer(f64, Frame, View);

impl Stage {
    pub fn new() -> Self {
        let mut r = Rng::new(77);
        let motes = (0..DUST).map(|_| vec3(r.f(), r.f(), r.f()) * 2.0 - 1.0).collect();
        Self { site: None, at: "", cockpit: None, motes }
    }

    /// วาดหนึ่งภาพ คืน true เมื่อเพิ่งเข้าฉากใหม่
    pub fn paint(&mut self, w: &World, cam: &Cam, gl: &mut Renderer, p: &Paint) -> bool {
        gl.set_rich(p.rich);
        let new = self.at != w.at;
        if new {
            self.at = w.at;
            self.site = (w.at != SOLAR).then(|| Site::new(w.at));
            gl.forget_clouds();
        }
        let rot = cam.rot.as_quat();
        let per = p.size.1 as f32 / (2.0 * cam.tan.y);
        let mut layers = Vec::new();
        let many = w.sys.bodies.len() > 1;
        if many {
            self.bodies(w, cam, per, p.time, &mut layers);
        }
        let hole = self.site.as_ref().filter(|s| s.is_hole()).map(Site::disk);
        if let Some(site) = self.site.as_mut() {
            let (o, unit) = (w.offset(0) + cam.off, w.sys.unit);
            let b = &w.sys.bodies[0];
            let period = if let Kind::Pulsar(s) = b.kind { s } else { 0.0 };
            let eye = (o / unit).as_vec3();
            let now = Now {
                t: w.site_t as f32,
                eye,
                axis: hazard::beam_axis(period, w.site_t).as_vec3(),
                blast: hazard::blast(b.slug, w.site_t).map(|b| (b.0 as f32, b.1 as f32)),
                fuse: (hazard::BLAST_AT - w.site_t) as f32,
            };
            let d = eye.length();
            let near = ((d - 1.0).max(0.1) * 0.1).clamp(0.002, 2.0);
            layers.push(Layer(o.length(), site.frame(&now), View::new(eye, rot, cam.tan, near, d + 90.0)));
        }

        gl.sky(&self.sky(w, cam, many, hole), &self.sky_view(w, cam, hole.is_some()), p.size, p.time, p.quality);
        layers.sort_by(|a, b| b.0.total_cmp(&a.0));
        for Layer(_, f, v) in &layers {
            gl.layer(f, v, p.size, p.time, p.quality);
        }
        if w.warp.is_none_or(|x| !x.in_tunnel()) {
            self.dust(w, cam, p, gl);
        }
        if let Some(k) = tunnel(w) {
            gl.tunnel(k, p.time, cam.tan.x / cam.tan.y);
        }
        self.craft(w, cam, p, gl);
        gl.bloom(p.size);
        new
    }

    fn sky_view(&self, w: &World, cam: &Cam, hole: bool) -> View {
        // ภาพหลุมดำคำนวณจากตำแหน่งกล้องในหน่วยรัศมีชวาร์ซชิลด์
        let eye = if hole { ((w.offset(0) + cam.off) / w.sys.unit).as_vec3() } else { Vec3::ZERO };
        View::new(eye, cam.rot.as_quat(), cam.tan, 0.1, 10.0)
    }

    fn sky(&self, w: &World, cam: &Cam, many: bool, hole: Option<f32>) -> Sky {
        let p = place(if w.at == SOLAR { "sun" } else { w.at });
        let ly = p.map_or(0.0, |p| p.ly);
        let home = w.at == SOLAR || (ly > 0.0 && ly < 200.0);
        let turn = if home {
            Mat3::IDENTITY
        } else {
            let k = w.at.bytes().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c.into()));
            Mat3::from_quat(Quat::from_euler(glam::EulerRot::YXZ, k as f32 * 0.01, k as f32 * 0.037, 0.4))
        };
        let sun = many.then(|| {
            let o = w.offset(0) + cam.off;
            let b = &w.sys.bodies[0];
            let k = if let Kind::Star(k) = b.kind { k } else { 5772.0 };
            let c = if w.at == SOLAR { [1.0, 0.9, 0.74] } else { blackbody(k as f32) };
            ((-o).normalize_or(DVec3::X).as_vec3(), (b.radius / o.length()).min(1.0) as f32, c)
        });
        // ดาวสว่างเต็มจอทำให้มองไม่เห็นดาวจางๆ เหมือนตาหรือกล้องจริง
        let (near, _) = w.clearance();
        let o = w.offset(near) + cam.off;
        let cover = (w.sys.bodies[near].radius / o.length()).min(1.0) as f32;
        let lit = if many && near > 0 {
            let to_sun = (w.offset(near) - w.offset(0)).normalize_or_zero();
            (o.normalize_or_zero().dot(to_sun) * 0.5 + 0.5) as f32
        } else {
            matches!(w.sys.bodies[near].kind, Kind::Star(_)) as u8 as f32
        };
        Sky {
            bright: 1.0 - 0.6 * smooth(0.05, 0.6, cover * lit),
            deep: p.is_some_and(|p| matches!(p.group, Group::Galaxies | Group::Universe)) && w.at != "lmc",
            sun,
            turn,
            hole,
        }
    }

    /// ดาวทุกดวงของระบบที่มีหลายวัตถุ
    fn bodies(&self, w: &World, cam: &Cam, per: f32, time: f32, out: &mut Vec<Layer>) {
        let rot = cam.rot.as_quat();
        let fwd = cam.rot * DVec3::NEG_Z;
        let star = &w.sys.bodies[0];
        let mut specks = Frame::default();
        for (i, b) in w.sys.bodies.iter().enumerate() {
            let o = w.offset(i) + cam.off;
            let d = o.length();
            let reach = b.bulk.max(b.ring).max(1.6) * 1.1 * b.radius;
            if (-o).dot(fwd) < -reach {
                continue;
            }
            let from_star = w.sys.pos(i, w.jd);
            let px = (b.radius * b.bulk / d) as f32 * per;
            if i > 0 && COMETS.contains(&b.slug) {
                let au = from_star.length() / AU;
                if au < 4.0 && d < 4e8 {
                    let ahead = w.sys.vel(i, w.jd).normalize_or_zero().as_vec3();
                    let f = body::tail(au as f32, from_star.normalize_or_zero().as_vec3(), ahead, time);
                    let v = View::new((o / 1e6).as_vec3(), rot, cam.tan, 0.01, (d / 1e6) as f32 + 60.0);
                    out.push(Layer(d * 1.0001, f, v));
                }
            }
            if px < if i == 0 { 3.0 } else { 0.7 } {
                if i > 0 {
                    speck(&mut specks, w, i, o, per);
                }
                continue;
            }
            let sun = (-from_star / b.radius).as_vec3();
            let turn = w.sys.rotation(i, w.jd).as_quat();
            let mut f = match b.slug {
                "voyager-1" => craft::voyager(turn, sun),
                "jwst" => craft::webb(turn, sun),
                "exoplanets" => continue, // ดาวแม่วาดโดย Site
                slug => body::real(slug, turn, sun, time),
            };
            if i > 0
                && let Some((at, r, umbra)) = shadow(w, i, star.radius)
                && let Some(s) = f.spheres.first_mut()
            {
                s.shade = Some(at.extend(r));
                s.umbra = Some(umbra);
                if b.slug == "moon" {
                    // แสงแดงที่บรรยากาศโลกหักเหเข้าไปในเงา
                    s.dusk = [0.26, 0.075, 0.03];
                }
                if b.slug == "earth"
                    && let Some(c) = f.spheres.get_mut(1)
                {
                    (c.shade, c.umbra) = (Some(at.extend(r)), Some(umbra));
                }
            }
            let eye = (o / b.radius).as_vec3();
            let (d, wide) = (eye.length(), (reach / b.radius) as f32);
            let skin = (d - b.bulk as f32).max(1e-4);
            let v = View::new(eye, rot, cam.tan, ((d - wide) * 0.95).max(skin * 0.2), d + wide.max(4.0));
            out.push(Layer(o.length(), f, v));
        }
        out.push(Layer(f64::INFINITY, specks, View::new(Vec3::ZERO, rot, cam.tan, 0.1, 10.0)));
    }

    /// ละอองฝุ่นรอบยานที่ทำให้รู้สึกถึงความเร็ว
    fn dust(&mut self, w: &World, cam: &Cam, p: &Paint, gl: &mut Renderer) {
        let v = w.ship.vel.length();
        let rate = (0.17 * (1.0 + v / 0.004).ln() as f32).min(2.6);
        if rate < 0.03 {
            return;
        }
        let dir = (w.ship.vel / v.max(1e-12)).as_vec3();
        let mut f = Frame::default();
        for m in &mut self.motes {
            *m -= dir * rate * p.dt;
            *m -= (*m * 0.5).round() * 2.0;
            let far = m.length();
            if !(0.08..1.0).contains(&far) {
                continue;
            }
            let k = smooth(1.0, 0.5, far) * smooth(0.08, 0.3, far) * (rate * 0.5).min(0.5);
            let tail = *m + dir * rate * 0.03;
            f.lines.push(te_scenes::frame::Line {
                a: *m,
                b: tail,
                ca: a([0.8, 0.88, 1.0], 0.0),
                cb: a([0.8, 0.88, 1.0], k),
                width: 1.0,
            });
        }
        let v = View::new(Vec3::ZERO, cam.rot.as_quat(), cam.tan, 0.02, 4.0);
        gl.layer(&f, &v, p.size, p.time, p.quality);
    }

    fn craft(&mut self, w: &World, cam: &Cam, p: &Paint, gl: &mut Renderer) {
        let back = w.ship.att.inverse();
        // นอกระบบดาวใช้แสงจากวัตถุที่มาเยี่ยม
        let mut light = (back * -(w.offset(0) + cam.off)).normalize_or(DVec3::Y).as_vec3();
        if !cam.chase {
            if self.cockpit.as_ref().is_none_or(|c| (c.0, c.1) != (cam.tan, p.look)) {
                self.cockpit = Some((cam.tan, p.look, craft::cockpit(cam.tan, &p.look)));
            }
            if let Some((_, _, f)) = &mut self.cockpit {
                f.light = light * 1e4;
                let v = View::new(Vec3::ZERO, Quat::IDENTITY, cam.tan, 0.05, 6.0);
                gl.layer(f, &v, p.size, p.time, p.quality);
                let live = craft::screens(cam.tan, &p.look, p.time, w.ship.throttle.abs() as f32);
                gl.layer(&live, &v, p.size, p.time, p.quality);
            }
            return;
        }
        if w.dead() && !p.show {
            return;
        }
        let fast = w.ship.cruise || w.warp.is_some();
        let push = if w.warp.is_some() { 1.0 } else { w.ship.throttle.abs() as f32 };
        let mut ambient = if w.at == SOLAR { 0.08 } else { 0.13 };
        let mut push = push;
        if p.show {
            // ในโรงเก็บยานใช้ไฟส่องจากหลังกล้อง จึงเห็นสีชัดแม้จอดอยู่ในเงามืด
            light = (back * cam.rot * DVec3::new(-0.8, 0.52, 0.22)).normalize().as_vec3();
            (ambient, push) = (0.13, 0.45);
        }
        let (near, _) = w.clearance();
        let planet = (w.sys.bodies.len() > 1 && near > 0).then(|| {
            let (b, o) = (&w.sys.bodies[near], w.offset(near));
            let wide = (b.radius / o.length()).min(0.999) as f32;
            ((back * -o.normalize_or(DVec3::Y)).as_vec3(), wide, tint(b.slug).map(|c| c * c * 0.8))
        });
        let mut f = Frame::default();
        ship::exhaust(&mut f, &p.look, push, fast, p.time);
        let eye = (back * cam.off * 1000.0).as_vec3();
        let v = View::new(eye, (back * cam.rot).as_quat(), cam.tan, 1.0, 500.0);
        let turn = Mat3::from_quat(w.ship.att.as_quat());
        gl.craft(&Craft { look: &p.look, light, ambient, turn, planet, power: push }, &f, &v, p.size, p.time);
    }
}

/// ความทึบของอุโมงค์วาร์ป
fn tunnel(w: &World) -> Option<f32> {
    use tg_sim::world::{SPOOL, TUNNEL};
    let t = w.warp?.t as f32;
    let (s, n) = (SPOOL as f32, TUNNEL as f32);
    let k = smooth(s - 0.35, s, t) * smooth(s + n, s + n - 0.9, t);
    (k > 0.0).then_some(k)
}

/// ดาวที่เล็กกว่าหนึ่งจุดบนจอ ความสว่างตามอันดับความสว่างปรากฏ
fn speck(f: &mut Frame, w: &World, i: usize, o: DVec3, per: f32) {
    let b = &w.sys.bodies[i];
    let (d, s) = (o.length(), w.sys.pos(i, w.jd));
    let glow = if w.at == SOLAR { 1.0 } else { 5.5e-4 };
    let phase = o.normalize_or_zero().dot(-s.normalize_or_zero()) * 0.5 + 0.5;
    // แสงที่สะท้อนมาถึงเราเทียบกับดวงอาทิตย์ที่ 1 au
    let flux = 0.4 * (b.radius / d).powi(2) * phase * glow * (AU / s.length()).powi(2);
    let mag = -26.74 - 2.5 * flux.max(1e-30).log10();
    let wanted = w.target == Some(i);
    if mag > 7.5 && !wanted {
        return;
    }
    let mag = mag.min(if wanted { 3.5 } else { 7.5 }) as f32;
    let px = (3.6 + (1.0 - mag) * 0.7).clamp(1.8, 11.0);
    let bright = 10f32.powf(-0.17 * (mag - 2.0)).clamp(0.06, 1.0);
    f.dot((-o / d).as_vec3(), px * 2.2 / per, a(tint(b.slug), bright));
}

fn tint(slug: &str) -> Rgb {
    match slug {
        "mars" => [1.0, 0.62, 0.42],
        "jupiter" | "saturn" | "venus" => [1.0, 0.92, 0.76],
        "earth" | "neptune" => [0.6, 0.76, 1.0],
        "uranus" => [0.68, 0.94, 1.0],
        "io" => [1.0, 0.9, 0.6],
        _ => mix(WHITE, [0.85, 0.85, 0.9], 0.5),
    }
}

type Shadow = (Vec3, f32, (f32, f32));

/// เงาจากดาวแม่ ดวงจันทร์ หรือพี่น้องที่ตกลงบนดวง `i` (ตำแหน่ง, รัศมี, ขอบเงามืดกับเงามัว) ในหน่วยรัศมีของดวงนั้น
fn shadow(w: &World, i: usize, star_r: f64) -> Option<Shadow> {
    let b = &w.sys.bodies[i];
    let here = w.sys.pos(i, w.jd);
    let to_star = -here.normalize_or(DVec3::X);
    let family = |j: usize| {
        let p = w.sys.bodies[j].parent;
        b.parent == Some(j) || p == Some(i) || (p == b.parent && p != Some(0))
    };
    let mut best: Option<(f64, Shadow)> = None;
    for j in (1..w.sys.bodies.len()).filter(|&j| j != i && family(j)) {
        let c = &w.sys.bodies[j];
        let rel = w.sys.pos(j, w.jd) - here;
        let along = rel.dot(to_star);
        if along <= 0.0 {
            continue;
        }
        let miss = (rel - to_star * along).length();
        let far = here.length();
        let (inner, outer) =
            (c.radius - along * (star_r - c.radius) / far, c.radius + along * (star_r + c.radius) / far);
        if miss < b.radius + outer && best.as_ref().is_none_or(|x| c.radius > x.0) {
            let k = 1.0 / b.radius;
            let edge = ((inner * k) as f32, (outer * k) as f32);
            best = Some((c.radius, ((rel * k).as_vec3(), (c.radius * k) as f32, edge)));
        }
    }
    best.map(|b| b.1)
}
