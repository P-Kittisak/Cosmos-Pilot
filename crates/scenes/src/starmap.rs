//! แผนที่ดาวจริงจากแคตตาล็อกฮิปปาร์คอส ใช้เป็นฉากหลังของทุกฉาก
//! สร้างไฟล์ด้วย `scripts/make-stars.mjs` ดาวละ 6 ไบต์ เรียงจากสว่างไปจาง

use crate::frame::{Rgb, blackbody, mix};
use glam::{Mat3, Vec3, vec3};

/// ความเอียงของแกนโลก J2000 (องศา)
const OBLIQUITY: f32 = 23.439_28;

#[derive(Clone, Copy, Debug)]
pub struct Star {
    /// ทิศในพิกัดของฉาก (ระนาบ xz คือสุริยวิถี)
    pub dir: Vec3,
    /// โชติมาตรปรากฏ ยิ่งน้อยยิ่งสว่าง
    pub mag: f32,
    pub color: Rgb,
}

/// เมทริกซ์แปลงทิศในฉากเป็นพิกัดศูนย์สูตรท้องฟ้า (x ชี้จุดวสันตวิษุวัต, z ชี้ขั้วฟ้าเหนือ)
pub fn to_equatorial() -> Mat3 {
    from_equatorial().transpose()
}

fn from_equatorial() -> Mat3 {
    let (s, c) = OBLIQUITY.to_radians().sin_cos();
    // แถวตามแกนสุริยวิถี แล้วสลับแกนเป็น (x, z, -y) แบบเดียวกับ `system::ecl`
    Mat3::from_cols(Vec3::X, vec3(0.0, -s, -c), vec3(0.0, c, -s))
}

/// ทิศในฉากของพิกัดท้องฟ้า (องศา)
pub fn direction(ra: f32, dec: f32) -> Vec3 {
    let (sr, cr) = ra.to_radians().sin_cos();
    let (sd, cd) = dec.to_radians().sin_cos();
    from_equatorial() * vec3(cd * cr, cd * sr, sd)
}

/// อุณหภูมิผิวจากดัชนีสี B−V (Ballesteros 2012)
fn temperature(bv: f32) -> f32 {
    4600.0 * (1.0 / (0.92 * bv + 1.7) + 1.0 / (0.92 * bv + 0.62))
}

pub fn decode(data: &[u8]) -> Vec<Star> {
    data.as_chunks::<6>()
        .0
        .iter()
        .map(|b| {
            let ra = f32::from(u16::from_le_bytes([b[0], b[1]])) / 65536.0 * 360.0;
            let dec = f32::from(i16::from_le_bytes([b[2], b[3]])) / 32767.0 * 90.0;
            let bv = f32::from(b[5]) / 80.0 - 0.5;
            Star {
                dir: direction(ra, dec),
                mag: f32::from(b[4]) / 20.0 - 2.0,
                color: mix([1.0; 3], blackbody(temperature(bv)), 0.8),
            }
        })
        .collect()
}
