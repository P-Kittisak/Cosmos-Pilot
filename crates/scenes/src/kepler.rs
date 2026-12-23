//! ตำแหน่งดาวเคราะห์จากองค์ประกอบวงโคจรโดยประมาณของ JPL (ใช้ได้ ค.ศ. 1800 ถึง 2050)
//! <https://ssd.jpl.nasa.gov/planets/approx_pos.html>

use glam::{DVec3, dvec3};

/// a (au), e, I, L, longitude of perihelion, longitude of ascending node (องศา) และอัตราต่อศตวรรษ
pub struct Elements(pub [f64; 6], pub [f64; 6]);

pub const PLANETS: [(&str, Elements); 8] = [
    (
        "mercury",
        Elements(
            [0.38709927, 0.20563593, 7.00497902, 252.2503235, 77.45779628, 48.33076593],
            [0.00000037, 0.00001906, -0.00594749, 149472.67411175, 0.16047689, -0.12534081],
        ),
    ),
    (
        "venus",
        Elements(
            [0.72333566, 0.00677672, 3.39467605, 181.9790995, 131.60246718, 76.67984255],
            [0.0000039, -0.00004107, -0.0007889, 58517.81538729, 0.00268329, -0.27769418],
        ),
    ),
    (
        "earth",
        Elements(
            [1.00000261, 0.01671123, -0.00001531, 100.46457166, 102.93768193, 0.0],
            [0.00000562, -0.00004392, -0.01294668, 35999.37244981, 0.32327364, 0.0],
        ),
    ),
    (
        "mars",
        Elements(
            [1.52371034, 0.0933941, 1.84969142, -4.55343205, -23.94362959, 49.55953891],
            [0.00001847, 0.00007882, -0.00813131, 19140.30268499, 0.44441088, -0.29257343],
        ),
    ),
    (
        "jupiter",
        Elements(
            [5.202887, 0.04838624, 1.30439695, 34.39644051, 14.72847983, 100.47390909],
            [-0.00011607, -0.00013253, -0.00183714, 3034.74612775, 0.21252668, 0.20469106],
        ),
    ),
    (
        "saturn",
        Elements(
            [9.53667594, 0.05386179, 2.48599187, 49.95424423, 92.59887831, 113.66242448],
            [-0.0012506, -0.00050991, 0.00193609, 1222.49362201, -0.41897216, -0.28867794],
        ),
    ),
    (
        "uranus",
        Elements(
            [19.18916464, 0.04725744, 0.77263783, 313.23810451, 170.9542763, 74.01692503],
            [-0.00196176, -0.00004397, -0.00242939, 428.48202785, 0.40805281, 0.04240589],
        ),
    ),
    (
        "neptune",
        Elements(
            [30.06992276, 0.00859048, 1.77004347, -55.12002969, 44.96476227, 131.78422574],
            [0.00026291, 0.00005105, 0.00035372, 218.45945325, -0.32241464, -0.00508664],
        ),
    ),
];

/// วัตถุเล็ก: a (au), e, i, Ω, ω (องศา) และวันจูเลียนที่ผ่านจุดใกล้ดวงอาทิตย์ที่สุด (โดยประมาณ)
pub const SMALL: [(&str, [f64; 6]); 6] = [
    ("ceres", [2.766, 0.0785, 10.59, 80.27, 73.4, 2459921.0]),
    ("pluto", [39.48, 0.2488, 17.16, 110.3, 113.8, 2447891.8]),
    ("haumea", [43.12, 0.196, 28.21, 122.2, 238.8, 2500500.0]),
    ("makemake", [45.43, 0.161, 28.98, 79.6, 294.8, 2408000.0]),
    ("eris", [67.86, 0.436, 44.04, 35.95, 151.6, 2545600.0]),
    ("halley", [17.83, 0.9671, 162.26, 58.42, 111.33, 2446467.4]),
];

pub const J2000: f64 = 2451545.0;

/// แก้สมการเคปเลอร์ M = E - e sin E คืนค่า E (เรเดียน)
pub fn eccentric_anomaly(mean: f64, e: f64) -> f64 {
    let m = (mean + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    let mut x = if e > 0.8 { std::f64::consts::PI * m.signum() } else { m + e * m.sin() };
    for _ in 0..50 {
        let d = (x - e * x.sin() - m) / (1.0 - e * x.cos());
        x -= d;
        if d.abs() < 1e-12 {
            break;
        }
    }
    x
}

/// ตำแหน่งในพิกัดสุริยวิถี J2000 จากองค์ประกอบวงโคจร มุมเป็นองศา `ea` เป็นเรเดียน
pub fn on_orbit(a: f64, e: f64, i: f64, node: f64, peri: f64, ea: f64) -> DVec3 {
    let (x, y) = (a * (ea.cos() - e), a * (1.0 - e * e).sqrt() * ea.sin());
    let (sw, cw) = peri.to_radians().sin_cos();
    let (so, co) = node.to_radians().sin_cos();
    let (si, ci) = i.to_radians().sin_cos();
    dvec3(
        (cw * co - sw * so * ci) * x + (-sw * co - cw * so * ci) * y,
        (cw * so + sw * co * ci) * x + (-sw * so + cw * co * ci) * y,
        sw * si * x + cw * si * y,
    )
}

impl Elements {
    fn at(&self, jd: f64) -> [f64; 6] {
        let t = (jd - J2000) / 36525.0;
        std::array::from_fn(|k| self.0[k] + self.1[k] * t)
    }

    pub fn position(&self, jd: f64) -> DVec3 {
        let [a, e, i, l, w, o] = self.at(jd);
        on_orbit(a, e, i, o, w - o, eccentric_anomaly((l - w).to_radians(), e))
    }

    /// จุดบนวงโคจรทั้งวง
    pub fn orbit(&self, jd: f64, n: usize) -> Vec<DVec3> {
        let [a, e, i, _, w, o] = self.at(jd);
        (0..=n).map(|k| on_orbit(a, e, i, o, w - o, k as f64 / n as f64 * std::f64::consts::TAU)).collect()
    }
}

pub fn small_position(o: &[f64; 6], jd: f64) -> DVec3 {
    let period = 365.25 * o[0].powf(1.5);
    let mean = (jd - o[5]) / period * std::f64::consts::TAU;
    on_orbit(o[0], o[1], o[2], o[3], o[4], eccentric_anomaly(mean, o[1]))
}

pub fn small_orbit(o: &[f64; 6], n: usize) -> Vec<DVec3> {
    (0..=n).map(|k| on_orbit(o[0], o[1], o[2], o[3], o[4], k as f64 / n as f64 * std::f64::consts::TAU)).collect()
}

/// (ปี, เดือน, วัน) ตามปฏิทินเกรกอเรียน
pub fn calendar(jd: f64) -> (i64, i64, i64) {
    let z = (jd + 0.5).floor() as i64;
    let l = z + 68569;
    let n = 4 * l / 146097;
    let l = l - (146097 * n + 3) / 4;
    let i = 4000 * (l + 1) / 1461001;
    let l = l - 1461 * i / 4 + 31;
    let j = 80 * l / 2447;
    let d = l - 2447 * j / 80;
    let l = j / 11;
    (100 * (n - 49) + i + l, j + 2 - 12 * l, d)
}

pub fn thai_date(jd: f64) -> String {
    const M: [&str; 12] =
        ["ม.ค.", "ก.พ.", "มี.ค.", "เม.ย.", "พ.ค.", "มิ.ย.", "ก.ค.", "ส.ค.", "ก.ย.", "ต.ค.", "พ.ย.", "ธ.ค."];
    let (y, m, d) = calendar(jd);
    format!("{d} {} ค.ศ. {y}", M[(m - 1).clamp(0, 11) as usize])
}
