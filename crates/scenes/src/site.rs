//! สถานที่นอกระบบสุริยะที่บินเข้าไปได้ หนึ่งหน่วยเท่ากับ `System::unit` ของสถานที่นั้น

use crate::cloud::Rng;
use crate::frame::*;
use crate::sky::dipole;
use crate::{Ctx, Scene};
use glam::{Quat, Vec3, vec3};
use std::f32::consts::{PI, TAU};
use te_content::library;

pub struct Now {
    /// วินาทีนับจากมาถึง
    pub t: f32,
    pub eye: Vec3,
    /// แกนลำรังสีของพัลซาร์
    pub axis: Vec3,
    /// คลื่นกระแทก (รัศมี, ความแรง)
    pub blast: Option<(f32, f32)>,
    /// วินาทีจนถึงการระเบิด
    pub fuse: f32,
}

/// ภาพของสถานที่หนึ่งแห่ง
pub struct Site {
    slug: &'static str,
    /// ฉากจากเว็บท่องเอกภพ (กาแล็กซีและใยเอกภพ)
    scene: Option<Scene>,
}

impl Site {
    pub fn new(slug: &'static str) -> Self {
        let scene = library()
            .topic(slug)
            .filter(|t| t.scene.starts_with("galaxy:") || matches!(t.scene.as_str(), "collision" | "antennae" | "web"))
            .and_then(crate::build);
        Self { slug, scene }
    }

    /// ฉากที่เห็นทั้งท้องฟ้าโค้งตามหลุมดำ
    pub fn is_hole(&self) -> bool {
        matches!(self.slug, "black-hole" | "quasar")
    }

    pub fn frame(&mut self, n: &Now) -> Frame {
        if let Some(s) = &mut self.scene {
            let p = s.defaults();
            let mut f = s.frame(&Ctx { t: n.t, now: 0.0, p: &p, eye: n.eye });
            f.labels.clear();
            f.anchors.clear();
            f.lines.clear();
            return f;
        }
        let mut f = Frame { light: Vec3::ZERO, ..Frame::default() };
        match self.slug {
            "planetary-nebula" => {
                // จากโลกเรามองเฮลิกซ์เกือบตรงแนวขั้ว จึงเห็นเป็นวงแหวน
                let pole = vec3(0.1, 0.45, 1.0).normalize();
                f.fog(Vec3::ZERO, Quat::from_rotation_arc(Vec3::Y, pole), 1.0, FogKind::Planetary, 1.0);
                f.glow(Vec3::ZERO, 0.05, blackbody(30000.0), 1.0);
                f.glow(Vec3::ZERO, 0.012, WHITE, 1.0);
            }
            "star-formation" => orion(&mut f),
            "planet-formation" => young_disk(&mut f, n.t),
            "red-giant" => star(&mut f, 1.0, [1.0, 0.56, 0.27], 0.25, n.t),
            "white-dwarf" => star(&mut f, 1.0, [1.0, 0.93, 0.84], 0.0, n.t),
            "exoplanets" => star(&mut f, 1.0, [1.0, 0.36, 0.16], 0.6, n.t),
            "cepheid" => {
                // เดลตาเซเฟอัส 5.366 วันต่อรอบ เกมใช้ 2 วินาทีต่อวัน สว่างขึ้นเร็ว จางลงช้า
                let k = (n.t / 10.73).fract();
                let bright = if k < 0.3 { smooth(0.0, 0.3, k) } else { 1.0 - smooth(0.3, 1.0, k) };
                let c = blackbody(5400.0 + 1200.0 * bright);
                star(&mut f, 1.0 + 0.05 * (TAU * (k - 0.1)).sin(), c, 0.05, n.t);
                f.glow(Vec3::ZERO, 5.0 + 3.0 * bright, c, 0.1 + 0.35 * bright);
            }
            "pulsar" => neutron_star(&mut f, n, CYAN, false),
            "magnetar" => neutron_star(&mut f, n, VIOLET, true),
            "supernova-cc" => supergiant(&mut f, n),
            "supernova-ia" => feeding_dwarf(&mut f, n),
            "kilonova" => merger(&mut f, n),
            "quasar" => jets(&mut f, n.t),
            "cmb" => {
                f.sphere(Vec3::ZERO, 1.0, Mat::Cmb).rot(Quat::from_rotation_y(n.t * 0.004));
            }
            _ => {}
        }
        f
    }

    /// ความสว่างของจานก๊าซรอบหลุมดำ
    pub fn disk(&self) -> f32 {
        if self.slug == "quasar" { 1.5 } else { 0.8 }
    }
}

fn star(f: &mut Frame, r: f32, c: Rgb, spots: f32, t: f32) {
    f.sphere(Vec3::ZERO, r, Mat::Star(c, spots)).rot(Quat::from_rotation_y(t * 0.01));
    f.glow(Vec3::ZERO, r * 3.4, c, 0.3);
}

fn orion(f: &mut Frame) {
    f.fog(Vec3::ZERO, Quat::from_rotation_z(0.3), 1.0, FogKind::Emission, 1.0);
    let mut r = Rng::new(42);
    // กระจุกดาวอายุน้อยที่ทำให้ก๊าซเรืองแสง สี่ดวงแรกคือกลุ่มทราพีเซียม
    for i in 0..230 {
        let near = i < 4;
        let p = r.dir() * if near { 0.012 } else { 0.7 * r.f().powf(1.6) };
        let k = r.f();
        let c = if near { [0.75, 0.85, 1.0] } else { mix([1.0, 0.78, 0.6], [0.7, 0.82, 1.0], k) };
        f.glow(p, if near { 0.03 } else { 0.004 + 0.008 * k * k }, c, 1.0);
    }
}

/// ช่องว่างในจานของ HL Tauri จากภาพ ALMA (au): 13, 32, 42, 50, 64, 74, 91
fn young_disk(f: &mut Frame, t: f32) {
    let gaps = [(0.13, 0.025), (0.32, 0.025), (0.42, 0.012), (0.5, 0.012), (0.64, 0.02), (0.74, 0.03), (0.91, 0.02)];
    let mut edge = 0.015;
    for (at, half) in gaps.into_iter().chain([(1.03, 0.0)]) {
        let c = mix([1.0, 0.72, 0.4], [0.85, 0.36, 0.18], at);
        f.ring(Vec3::ZERO, Quat::IDENTITY, edge, at - half, RingKind::Hot(c), 0.85 - 0.45 * at);
        edge = at + half;
    }
    f.fog(Vec3::ZERO, Quat::IDENTITY, 1.15, FogKind::Disk, 0.8);
    f.glow(Vec3::ZERO, 0.3, [1.0, 0.8, 0.55], 0.7);
    f.glow(Vec3::ZERO, 0.03, WHITE, 1.0);
    let mut r = Rng::new(8);
    for i in 0..700 {
        let age = (r.f() + t * 0.05).fract();
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let w = 0.008 + 0.05 * age;
        let p = vec3(r.gauss() * w, s * (0.03 + 1.5 * age), r.gauss() * w);
        f.dot(p, 0.03 + 0.05 * age, a([0.55, 0.75, 1.0], 0.2 * (1.0 - age)));
    }
}

fn neutron_star(f: &mut Frame, n: &Now, c: Rgb, magnetar: bool) {
    let q = Quat::from_rotation_arc(Vec3::Y, n.axis);
    f.sphere(Vec3::ZERO, 1.0, Mat::Star([0.72, 0.86, 1.0], 0.0)).rot(q);
    f.glow(Vec3::ZERO, 4.5, c, 0.45);
    for lat in [40.0f32, 52.0, 62.0, 69.0] {
        for i in 0..12 {
            let pts: Vec<Vec3> =
                dipole(lat.to_radians(), i as f32 / 12.0 * TAU, 40).into_iter().map(|p| q * p).collect();
            f.path(&pts, a(c, if magnetar { 0.32 } else { 0.13 }), if magnetar { 1.6 } else { 1.0 });
        }
    }
    if magnetar {
        // แสงวาบแกมมาสั้นๆ ทุกราว 11 วินาที
        let k = (n.t / 11.0).fract();
        let flash = (1.0 - k * 9.0).max(0.0);
        f.glow(n.axis, 30.0 * flash + 0.01, [0.9, 0.82, 1.0], flash);
        let mut r = Rng::new(5);
        for _ in 0..500 {
            let d = (r.dir() + n.axis * 1.3).normalize();
            f.dot(d * (1.0 + k * 26.0 * (0.6 + 0.4 * r.f())), 0.16 + k, a(c, 0.4 * (1.0 - k).powi(2)));
        }
        return;
    }
    for s in [1.0, -1.0] {
        let to = |d: f32| n.axis * s * d;
        f.cone_fade(to(0.95), to(75.0), 0.12, 13.0, a(c, 0.17), a(c, 0.0));
        f.cone_fade(to(0.95), to(60.0), 0.06, 5.0, a(WHITE, 0.22), a(WHITE, 0.0));
    }
}

/// แสงวาบแรกของการระเบิด
fn flash(f: &mut Frame, at: Vec3, n: &Now, size: f32) {
    let since = -n.fuse;
    if since > 0.0 && since < 9.0 {
        let k = (-since * 0.55).exp();
        f.glow(at, size * (0.4 + since * 0.5), WHITE, k);
        f.glow(at, size * 3.0, [1.0, 0.9, 0.75], k * k);
    }
}

fn supergiant(f: &mut Frame, n: &Now) {
    let c = [1.0, 0.4, 0.2];
    match n.blast {
        None => {
            // ใกล้ระเบิดผิวดาวปั่นป่วน แล้วยุบก่อนระเบิดเสี้ยววินาที
            let near = smooth(9.0, 0.0, n.fuse);
            let r = (1.0 + 0.012 * near * (n.t * 7.0).sin()) * (1.0 - 0.75 * smooth(0.35, 0.0, n.fuse));
            star(f, r, mix(c, [1.0, 0.75, 0.55], near * 0.6), 0.5, n.t * (1.0 + 3.0 * near));
            f.glow(Vec3::ZERO, 5.0, c, 0.2 + 0.4 * near);
        }
        Some((r, power)) => {
            f.fog(Vec3::ZERO, Quat::from_rotation_y(0.4), r.max(0.4), FogKind::Remnant(power), 0.55 + 0.5 * power);
            flash(f, Vec3::ZERO, n, 9.0);
            f.glow(Vec3::ZERO, 0.3, [0.7, 0.85, 1.0], 0.9);
        }
    }
}

fn feeding_dwarf(f: &mut Frame, n: &Now) {
    let turn = Quat::from_rotation_y(n.t * 0.09);
    let wd = turn * vec3(3.1, 0.0, 0.0);
    let toward = wd.normalize();
    f.sphere(Vec3::ZERO, 1.0, Mat::Star([1.0, 0.5, 0.26], 0.2))
        .scale(vec3(1.2, 0.96, 0.96))
        .rot(Quat::from_rotation_arc(Vec3::X, toward));
    f.glow(Vec3::ZERO, 3.6, [1.0, 0.45, 0.2], 0.35);
    if let Some((r, power)) = n.blast {
        f.fog(wd, Quat::IDENTITY, r.max(0.3), FogKind::Remnant(power), 0.55 + 0.5 * power);
        flash(f, wd, n, 11.0);
        return;
    }
    let side = Vec3::Y.cross(toward);
    let mut r = Rng::new(9);
    for _ in 0..900 {
        // ก๊าซไหลผ่านจุด L1 แล้วม้วนเข้าจาน
        let s = (r.f() + n.t * 0.07).fract();
        let p = if s < 0.4 {
            let u = s / 0.4;
            (toward * 1.18).lerp(wd + side * 0.85, u) + side * 0.4 * (u * PI).sin()
        } else {
            let u = (s - 0.4) / 0.6;
            wd + Quat::from_rotation_y(u * 14.0) * (side * (0.85 * (1.0 - u) + 0.05))
        };
        f.dot(p + r.dir() * 0.03 * r.f(), 0.07, [1.0, 0.62, 0.36, 0.4]);
    }
    f.ring(wd, Quat::IDENTITY, 0.05, 1.0, RingKind::Hot([1.0, 0.7, 0.45]), 0.9);
    f.glow(wd, 0.6, [0.8, 0.88, 1.0], 0.9);
    f.glow(wd, 0.12, WHITE, 1.0);
}

/// ดาวนิวตรอนสองดวงหมุนเข้าหากันเร็วขึ้นเรื่อยๆ (ช้ากว่าจริงมาก)
fn merger(f: &mut Frame, n: &Now) {
    if let Some((r, power)) = n.blast {
        f.fog(Vec3::ZERO, Quat::IDENTITY, r.max(0.4), FogKind::Kilonova(power), 0.45 + 0.6 * power);
        flash(f, Vec3::ZERO, n, 14.0);
        jets(f, n.t * 2.0);
        return;
    }
    let left = (n.fuse / 26.0).clamp(0.0, 1.0);
    // ระยะห่างหดตามกำลัง 1/4 ของเวลาที่เหลือ มุมสะสมจึงเป็นกำลัง 5/8
    let gap = 0.27 + 3.6 * left.powf(0.25);
    let w = -34.0 * left.powf(0.625);
    let mut r = Rng::new(6);
    for s in [1.0, -1.0] {
        let p = polar(gap * 0.5 * s, w);
        let stretch = 1.0 + 0.35 * smooth(1.4, 0.3, gap);
        f.sphere(p, 0.25, Mat::Star([0.75, 0.87, 1.0], 0.0))
            .scale(vec3(stretch, 1.0, 1.0))
            .rot(Quat::from_rotation_y(w));
        f.glow(p, 1.1, [0.6, 0.8, 1.0], 0.5);
        for _ in 0..240 {
            let back = r.f() * 1.6;
            let q = polar(gap * 0.5 * s * (1.0 + back * 0.5), w - back);
            f.dot(q + r.dir() * 0.04, 0.05, a([0.6, 0.78, 1.0], 0.3 * (1.0 - left) * (1.0 - back / 1.6)));
        }
    }
}

fn jets(f: &mut Frame, t: f32) {
    let mut r = Rng::new(66);
    for i in 0..1500 {
        let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let age = (r.f() + t * 0.08).fract();
        let w = (0.25 + 5.0 * age) * 0.35;
        let p = vec3(r.gauss() * w, s * (1.6 + 60.0 * age), r.gauss() * w);
        let knot = 1.0 + 0.6 * (age * 30.0 - t).sin();
        f.dot(p, 0.7 + 3.0 * age, a([0.5, 0.7, 1.0], 0.1 * (1.0 - age) * knot));
    }
}
