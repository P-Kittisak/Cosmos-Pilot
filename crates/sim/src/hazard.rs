//! สิ่งที่ทำอันตรายยาน ใช้ค่าจริงเท่าที่วัดได้

use crate::bodies::{Kind, System};
use glam::{DQuat, DVec3};
use std::f64::consts::TAU;

/// เกราะกันความร้อนของยานพาร์กเกอร์ทนได้ราวนี้ (K)
pub const HEAT_LIMIT: f64 = 1650.0;
/// คลื่นกระแทกเริ่มเมื่อผ่านไปกี่วินาที
pub const BLAST_AT: f64 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Alarm {
    #[default]
    None,
    Collision,
    Heat,
    Radiation,
    Beam,
    Gravity,
    Shock,
}

impl Alarm {
    pub fn text(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Collision => "ระวังชน ลดความเร็ว",
            Self::Heat => "ตัวถังร้อนเกิน ถอยห่างจากดาว",
            Self::Radiation => "รังสีสูง ออกจากบริเวณนี้",
            Self::Beam => "โดนลำรังสี ออกจากแนวกวาด",
            Self::Gravity => "แรงดึงเกินกำลังเครื่องยนต์ หันหนีแล้วเร่งเต็มที่",
            Self::Shock => "คลื่นกระแทกมาถึง หันหนีแล้วเร่งเต็มที่",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Status {
    /// ตัวถัง 0–100
    pub hull: f64,
    pub temp_k: f64,
    /// ซีเวิร์ตต่อวัน
    pub dose: f64,
    /// เวลาบนยานเดินเป็นกี่เท่าของเวลาไกลๆ
    pub clock_rate: f64,
    /// แรงขับที่เหลือใกล้หลุมดำ 0–1
    pub drive: f64,
    pub alarm: Alarm,
}

impl Default for Status {
    fn default() -> Self {
        Self { hull: 100.0, temp_k: 279.0, dose: 0.0, clock_rate: 1.0, drive: 1.0, alarm: Alarm::None }
    }
}

/// อุณหภูมิสมดุลของวัตถุดำทรงกลมที่ระยะ `d` จากดาวฤกษ์
pub fn equilibrium(star_k: f64, radius: f64, d: f64) -> f64 {
    star_k * (radius / (2.0 * d.max(radius))).sqrt()
}

/// รังสีในแถบรังสีดาวพฤหัสบดี (Sv/วัน) ผ่านค่าที่วงโคจรของไอโอ ยูโรปา แกนีมีด และคัลลิสโต
pub fn jupiter_dose(radii: f64) -> f64 {
    const AT: [(f64, f64); 4] = [(5.9, 36.0), (9.4, 5.4), (15.0, 0.08), (26.3, 0.0001)];
    if radii >= AT[3].0 {
        return 0.0;
    }
    let i = AT.iter().rposition(|a| a.0 <= radii).unwrap_or(0).min(2);
    let k = ((radii - AT[i].0) / (AT[i + 1].0 - AT[i].0)).max(-0.6);
    (AT[i].1.ln() + (AT[i + 1].1 / AT[i].1).ln() * k).exp()
}

/// แกนลำรังสีของพัลซาร์ ณ เวลา `t` ภาพในฉากใช้ฟังก์ชันเดียวกัน
pub fn beam_axis(period: f64, t: f64) -> DVec3 {
    if period <= 0.0 {
        return DVec3::Y;
    }
    DQuat::from_rotation_y((t / period).fract() * TAU) * DQuat::from_rotation_z(35f64.to_radians()) * DVec3::Y
}

/// รัศมีคลื่นกระแทกเทียบกับรัศมีวัตถุเดิม และความแรง 0–1
pub fn blast(slug: &str, t: f64) -> Option<(f64, f64)> {
    let (speed, reach) = match slug {
        "supernova-cc" => (0.75, 14.0),
        "supernova-ia" => (1.0, 16.0),
        "kilonova" => (2.6, 40.0),
        _ => return None,
    };
    let age = t - BLAST_AT;
    (age > 0.0).then(|| {
        let r = reach * (1.0 - (-speed * age / reach).exp());
        (r, (1.0 - r / reach).max(0.0))
    })
}

/// แรงขับที่เหลือเมื่ออยู่ห่างหลุมดำ `x` เท่าของรัศมีชวาร์ซชิลด์
pub fn drive_left(x: f64) -> f64 {
    ((x - 1.6) / 2.4).clamp(0.0, 1.0)
}

/// ความเร็วที่ถูกดูดเข้า (รัศมีชวาร์ซชิลด์ต่อวินาที) ปรับให้เล่นได้ ไม่ใช่ค่าจริง
pub fn infall(x: f64) -> f64 {
    if x > 12.0 { 0.0 } else { 0.25 * (3.0 / x).powi(2) * ((12.0 - x) / 9.0).min(1.0) }
}

/// คิดผลจากทุกวัตถุ คืนความเสียหายต่อวินาที
pub fn assess(sys: &System, offsets: &[DVec3], site_t: f64, s: &mut Status, dt: f64) -> f64 {
    let (mut heat4, mut dose, mut clock, mut drive): (f64, f64, f64, f64) = (2.7f64.powi(4), 0.0, 1.0, 1.0);
    let mut damage = 0.0;
    let mut alarm = Alarm::None;
    let mut raise = |a: Alarm, d: f64| {
        if d > damage || alarm == Alarm::None {
            alarm = a;
        }
        damage += d;
    };
    for (b, o) in sys.bodies.iter().zip(offsets) {
        let d = o.length();
        let blast = blast(b.slug, site_t);
        if let Kind::Star(k) = b.kind
            && blast.is_none()
        {
            heat4 += equilibrium(k, b.radius, d).powi(4);
        }
        if b.slug == "jupiter" {
            dose = jupiter_dose(d / b.radius);
        }
        if b.gm > 0.0 {
            // รัศมีชวาร์ซชิลด์ 2GM/c²
            let rs = 2.0 * b.gm / 8.987_551_787e10;
            clock *= (1.0 - rs / d).max(0.0).sqrt();
        }
        match b.kind {
            Kind::Hole => {
                let x = d / b.radius;
                drive = drive_left(x);
                if x < 3.2 {
                    raise(Alarm::Gravity, if x < 1.8 { 10.0 } else { 0.0 });
                }
            }
            Kind::Pulsar(p) if p > 0.0 => {
                let axis = beam_axis(p, site_t);
                if d < b.radius * 60.0 && o.normalize_or_zero().dot(axis).abs() > 11f64.to_radians().cos() {
                    raise(Alarm::Beam, 45.0);
                }
            }
            _ => {}
        }
        if let Some((r, power)) = blast
            && d < r * b.radius
        {
            raise(Alarm::Shock, 4.0 + 22.0 * power);
        }
    }
    let want = heat4.powf(0.25);
    s.temp_k += (want - s.temp_k) * (1.0 - (-dt / 2.5).exp());
    if s.temp_k > HEAT_LIMIT {
        raise(Alarm::Heat, (s.temp_k - HEAT_LIMIT) / 60.0 + 1.0);
    } else if s.temp_k > HEAT_LIMIT * 0.88 {
        raise(Alarm::Heat, 0.0);
    }
    if dose > 20.0 {
        raise(Alarm::Radiation, 0.42 * (dose / 36.0).min(5.0));
    }
    (s.dose, s.clock_rate, s.drive, s.alarm) = (dose, clock, drive, alarm);
    damage
}
