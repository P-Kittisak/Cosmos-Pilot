//! ฉาก 3D ทั้งหมดของเว็บ แต่ละฉากเป็นฟังก์ชันของเวลาและค่าที่ผู้ใช้ปรับ

pub mod body;
pub mod cloud;
mod cosmos;
pub mod craft;
mod fit;
pub mod frame;
mod galaxies;
mod gravity;
pub mod kepler;
mod know;
pub mod ship;
pub mod site;
mod sky;
pub mod starmap;
mod stars;
mod system;

use frame::{Backdrop, Frame};
use te_content::{Category, Topic};

#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Slider { min: f32, max: f32, step: f32, unit: &'static str },
    Toggle,
    Choice(&'static [&'static str]),
}

/// ค่าที่ผู้ใช้ปรับได้ ค่าทุกชนิดเก็บเป็น f32 (ปิด/เปิดคือ 0/1, ตัวเลือกคือลำดับ)
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub label: &'static str,
    pub control: Control,
    pub default: f32,
}

pub fn slider(label: &'static str, min: f32, max: f32, default: f32, step: f32, unit: &'static str) -> Param {
    Param { label, control: Control::Slider { min, max, step, unit }, default }
}

pub fn toggle(label: &'static str, on: bool) -> Param {
    Param { label, control: Control::Toggle, default: on as u8 as f32 }
}

pub fn choice(label: &'static str, options: &'static [&'static str]) -> Param {
    Param { label, control: Control::Choice(options), default: 0.0 }
}

impl Param {
    /// เลือกตัวเลือกเริ่มต้นที่ไม่ใช่ตัวแรก
    pub fn start(self, i: u8) -> Self {
        Self { default: f32::from(i), ..self }
    }

    pub fn range(&self) -> (f32, f32) {
        match self.control {
            Control::Slider { min, max, .. } => (min, max),
            Control::Toggle => (0.0, 1.0),
            Control::Choice(o) => (0.0, o.len() as f32 - 1.0),
        }
    }
}

/// มุมกล้องเริ่มต้น (องศา) และช่วงซูม
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub dist: f32,
    pub near: f32,
    pub far: f32,
    /// สัดส่วนกว้างต่อสูงที่ฉากต้องการ จอแคบกว่านี้กล้องจะเปิดมุมกว้างขึ้นให้เห็นครบ
    pub fit: f32,
}

impl Camera {
    pub fn fit(self, fit: f32) -> Self {
        Self { fit, ..self }
    }
}

pub fn cam(yaw: f32, pitch: f32, dist: f32) -> Camera {
    Camera { yaw, pitch, dist, near: dist * 0.3, far: dist * 4.0, fit: 1.05 }
}

pub struct Ctx<'a> {
    /// วินาทีนับจากเปิดฉาก หยุดเมื่อผู้ใช้กดหยุด
    pub t: f32,
    /// วันจูเลียนปัจจุบัน ณ ตอนเปิดฉาก
    pub now: f64,
    pub p: &'a [f32],
    /// ตำแหน่งกล้อง
    pub eye: glam::Vec3,
}

impl Ctx<'_> {
    pub fn on(&self, i: usize) -> bool {
        self.p[i] > 0.5
    }
    pub fn pick(&self, i: usize) -> usize {
        self.p[i].round() as usize
    }
    /// 0..1 วนซ้ำทุก `period` วินาที
    pub fn cycle(&self, period: f32) -> f32 {
        (self.t / period).rem_euclid(1.0)
    }
}

type Draw = Box<dyn FnMut(&mut Frame, &Ctx)>;

pub struct Scene {
    pub camera: Camera,
    pub params: Vec<Param>,
    /// ความสว่างของท้องฟ้าหลังฉาก
    sky: f32,
    draw: Draw,
}

impl Scene {
    fn new(camera: Camera, params: Vec<Param>, draw: impl FnMut(&mut Frame, &Ctx) + 'static) -> Self {
        Self { camera, params, sky: 1.0, draw: Box::new(draw) }
    }

    pub fn defaults(&self) -> Vec<f32> {
        self.params.iter().map(|p| p.default).collect()
    }

    pub fn frame(&mut self, ctx: &Ctx) -> Frame {
        let mut f = Frame { backdrop: Backdrop::Stars(self.sky), ..Frame::default() };
        (self.draw)(&mut f, ctx);
        f
    }
}

/// สร้างฉากของหัวข้อ คืน None ถ้าไม่รู้จักชื่อฉาก
pub fn build(topic: &Topic) -> Option<Scene> {
    let (kind, arg) = topic.scene.split_once(':').unwrap_or((&topic.scene, ""));
    let scene = match kind {
        "body" => body::body(arg, topic),
        "comet" => Some(body::comet(arg)),
        "galaxy" => galaxies::galaxy(arg),
        _ => system::build(kind)
            .or_else(|| galaxies::build(kind))
            .or_else(|| sky::build(kind))
            .or_else(|| stars::build(kind, arg))
            .or_else(|| gravity::build(kind))
            .or_else(|| cosmos::build(kind))
            .or_else(|| know::build(kind)),
    };
    // กาแล็กซีเป็นจุดดาวเหมือนกัน หรี่ฉากหลังลงไม่ให้กลืน
    let sky = if topic.category == Category::Galaxies || kind == "galaxy" { 0.5 } else { 1.0 };
    scene.map(|s| Scene { sky, ..s })
}

/// ตัวเลขมีจุลภาคคั่นหลักพัน
pub fn num(v: f32, digits: usize) -> String {
    let s = format!("{:.*}", digits, v.abs());
    let (int, frac) = s.split_once('.').map_or((s.as_str(), None), |(i, f)| (i, Some(f)));
    let mut out = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if let Some(f) = frac {
        out.push('.');
        out.push_str(f);
    }
    if v < 0.0 && out.chars().any(|c| c.is_ascii_digit() && c != '0') { format!("−{out}") } else { out }
}

/// เลขใหญ่หรือเล็กมากในรูป 1.2×10³
pub fn sci(v: f32) -> String {
    if v == 0.0 || !v.is_finite() {
        return "0".into();
    }
    let e = v.abs().log10().floor() as i32;
    if (-2..5).contains(&e) {
        return num(v, if e < 1 { 2 } else { 0 });
    }
    pow10(v / 10f32.powi(e), e)
}

pub fn pow10(mantissa: f32, exp: i32) -> String {
    let sup: String = exp
        .to_string()
        .chars()
        .map(|c| match c {
            '-' => '⁻',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '0' => '⁰',
            c => char::from_u32('⁰' as u32 + c as u32 - '0' as u32).unwrap_or(c),
        })
        .collect();
    format!("{mantissa:.1}×10{sup}")
}

/// บอกผู้อ่านว่าภาพในฉากมาจากข้อมูลจริงแค่ไหน
pub fn provenance(topic: &Topic) -> &'static str {
    const MAPPED: &str = "พื้นผิวมาจากแผนที่ที่ยานสำรวจถ่ายไว้ บริเวณเรียบคือส่วนที่ยังไม่มีภาพ รูปทรงและแสงเป็นภาพจำลอง";
    match topic.scene.split_once(':') {
        Some(("body", slug)) => match body::has_map(slug) {
            Some(true) => MAPPED,
            _ => "ดาวดวงนี้ไม่มีแผนที่พื้นผิวให้ใช้ พื้นผิวที่เห็นสร้างด้วยโค้ดจากสีและลักษณะที่วัดได้ ไม่ใช่ภาพถ่าย",
        },
        Some(("galaxy", _)) => {
            "กาแล็กซีในฉากสร้างจากจุดจำลองตามประเภท จำนวนแขน และสัดส่วนที่สังเกตได้ ตำแหน่งดาวแต่ละดวงไม่ใช่ของจริง"
        }
        _ => "ฉากนี้เป็นแบบจำลองเพื่ออธิบายหลักการ ขนาด ระยะ และเวลาถูกปรับให้มองเห็นพร้อมกันได้",
    }
}
