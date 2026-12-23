//! วงโคจรสองวัตถุ ทั้งวงรีและไฮเพอร์โบลา ผลลัพธ์อยู่ในพิกัดของฉาก (ระนาบ xz คือสุริยวิถี J2000)

use glam::{DVec3, dvec3};
use te_scenes::kepler::{eccentric_anomaly, on_orbit};

/// พิกัดสุริยวิถี (x, y, z) เป็นพิกัดฉากที่แกน y ชี้ขึ้น
pub fn ecl(p: DVec3) -> DVec3 {
    dvec3(p.x, p.z, -p.y)
}

/// ทิศในฉากของพิกัดศูนย์สูตรท้องฟ้า J2000 (องศา)
pub fn equatorial(ra: f64, dec: f64) -> DVec3 {
    let (sr, cr) = ra.to_radians().sin_cos();
    let (sd, cd) = dec.to_radians().sin_cos();
    let (s, c) = 23.439_291f64.to_radians().sin_cos();
    let (x, y, z) = (cd * cr, cd * sr, sd);
    ecl(dvec3(x, c * y + s * z, -s * y + c * z))
}

#[derive(Clone, Copy, Debug)]
pub struct Conic {
    pub e: f64,
    /// ระยะใกล้สุด (กม.)
    pub q: f64,
    pub i: f64,
    pub node: f64,
    pub peri: f64,
    /// วันจูเลียนที่ผ่านจุดใกล้สุด
    pub tp: f64,
    /// องศาต่อวัน
    pub n: f64,
}

impl Conic {
    pub fn position(&self, jd: f64) -> DVec3 {
        let mean = (self.n * (jd - self.tp)).to_radians();
        if self.e < 1.0 {
            let a = self.q / (1.0 - self.e);
            return ecl(on_orbit(a, self.e, self.i, self.node, self.peri, eccentric_anomaly(mean, self.e)));
        }
        // M = e sinh F − F
        let mut f = (2.0 * mean.abs() / self.e + 1.8).ln().copysign(mean);
        for _ in 0..60 {
            let d = (self.e * f.sinh() - f - mean) / (self.e * f.cosh() - 1.0);
            f -= d;
            if d.abs() < 1e-13 {
                break;
            }
        }
        let a = self.q / (self.e - 1.0);
        let (x, y) = (a * (self.e - f.cosh()), a * (self.e * self.e - 1.0).sqrt() * f.sinh());
        // หมุนแกนในระนาบวงโคจรด้วยสูตรเดียวกับวงรี: จุดที่ E=0 และ E=90° ของวงกลมคือแกน x และ y
        let ex = on_orbit(1.0, 0.0, self.i, self.node, self.peri, 0.0);
        let ey = on_orbit(1.0, 0.0, self.i, self.node, self.peri, std::f64::consts::FRAC_PI_2);
        ecl(ex * x + ey * y)
    }
}

/// ตำแหน่งดวงจันทร์เทียบกับโลก (กม.) จากพจน์หลักของทฤษฎี ELP ตาม Meeus, Astronomical Algorithms บทที่ 47
/// คลาดเคลื่อนราว 0.05 องศา พอให้อุปราคาตรงเวลาจริง
pub fn moon(jd: f64) -> DVec3 {
    let t = (jd - 2451545.0) / 36525.0;
    let r = |a: f64, b: f64| (a + b * t).rem_euclid(360.0).to_radians();
    let l = 218.3164477 + 481267.88123421 * t;
    let d = r(297.8501921, 445267.1114034);
    let m = r(357.5291092, 35999.0502909);
    let n = r(134.9633964, 477198.8675055);
    let f = r(93.272095, 483202.0175233);
    const LON: [(f64, f64, f64, f64, f64); 18] = [
        (6.288774, 0., 0., 1., 0.),
        (1.274027, 2., 0., -1., 0.),
        (0.658314, 2., 0., 0., 0.),
        (0.213618, 0., 0., 2., 0.),
        (-0.185116, 0., 1., 0., 0.),
        (-0.114332, 0., 0., 0., 2.),
        (0.058793, 2., 0., -2., 0.),
        (0.057066, 2., -1., -1., 0.),
        (0.053322, 2., 0., 1., 0.),
        (0.045758, 2., -1., 0., 0.),
        (-0.040923, 0., 1., -1., 0.),
        (-0.03472, 1., 0., 0., 0.),
        (-0.030383, 0., 1., 1., 0.),
        (0.015327, 2., 0., 0., -2.),
        (-0.012528, 0., 0., 1., 2.),
        (0.01098, 0., 0., 1., -2.),
        (0.010675, 4., 0., -1., 0.),
        (0.010034, 0., 0., 3., 0.),
    ];
    const LAT: [(f64, f64, f64, f64, f64); 10] = [
        (5.128122, 0., 0., 0., 1.),
        (0.280602, 0., 0., 1., 1.),
        (0.277693, 0., 0., 1., -1.),
        (0.173237, 2., 0., 0., -1.),
        (0.055413, 2., 0., -1., 1.),
        (0.046271, 2., 0., -1., -1.),
        (0.032573, 2., 0., 0., 1.),
        (0.017198, 0., 0., 2., 1.),
        (0.009266, 2., 0., 1., -1.),
        (0.008822, 0., 0., 2., -1.),
    ];
    const DIST: [(f64, f64, f64, f64, f64); 12] = [
        (-20905.355, 0., 0., 1., 0.),
        (-3699.111, 2., 0., -1., 0.),
        (-2955.968, 2., 0., 0., 0.),
        (-569.925, 0., 0., 2., 0.),
        (48.888, 0., 1., 0., 0.),
        (246.158, 2., 0., -2., 0.),
        (-152.138, 2., -1., -1., 0.),
        (-170.733, 2., 0., 1., 0.),
        (-204.586, 2., -1., 0., 0.),
        (-129.62, 0., 1., -1., 0.),
        (108.743, 1., 0., 0., 0.),
        (104.755, 0., 1., 1., 0.),
    ];
    let arg = |k: &(f64, f64, f64, f64, f64)| k.1 * d + k.2 * m + k.3 * n + k.4 * f;
    let sum = |v: &[(f64, f64, f64, f64, f64)]| v.iter().map(|k| k.0 * arg(k).sin()).sum::<f64>();
    // ถอยการส่ายของแกนโลกกลับไปยังสุริยวิถี J2000
    let lon = (l + sum(&LON) - 1.396971 * t).to_radians();
    let lat = sum(&LAT).to_radians();
    let dist = 385_000.56 + DIST.iter().map(|k| k.0 * arg(k).cos()).sum::<f64>();
    ecl(dvec3(lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()) * dist)
}
