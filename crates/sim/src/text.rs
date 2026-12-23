//! ตัวเลขบนหน้าปัดเป็นข้อความไทย

use crate::bodies::{AU, LIGHT, LY};

/// ใส่จุลภาคคั่นหลักพัน
pub fn commas(v: f64) -> String {
    let digits = format!("{:.0}", v.abs());
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if v <= -0.5 { format!("-{out}") } else { out }
}

/// ตัวเลขอ่านง่าย ใช้คำว่าล้านเมื่อใหญ่มาก
pub fn big(v: f64) -> String {
    let a = v.abs();
    if a >= 1e18 {
        format!("{} ล้านล้านล้าน", small(v / 1e18))
    } else if a >= 1e12 {
        format!("{} ล้านล้าน", small(v / 1e12))
    } else if a >= 1e6 {
        format!("{} ล้าน", small(v / 1e6))
    } else {
        small(v)
    }
}

fn small(v: f64) -> String {
    let a = v.abs();
    if a >= 100.0 {
        commas(v)
    } else if a >= 10.0 {
        format!("{v:.1}")
    } else {
        format!("{v:.2}")
    }
}

/// คำไทยเขียนติดกัน ตัวเลขกับหน่วยเว้นวรรค
fn unit(n: String, unit: &str) -> String {
    if n.ends_with("ล้าน") { format!("{n}{unit}") } else { format!("{n} {unit}") }
}

pub fn distance(km: f64) -> String {
    let km = km.max(0.0);
    if km < 1.0 {
        format!("{:.0} ม.", km * 1000.0)
    } else if km < 1e6 {
        format!("{} กม.", if km < 100.0 { format!("{km:.1}") } else { commas(km) })
    } else if km < 0.3 * AU {
        unit(big(km), "กม.")
    } else if km < 0.1 * LY {
        format!("{} au", small(km / AU))
    } else {
        unit(big(km / LY), "ปีแสง")
    }
}

pub fn speed(kms: f64) -> String {
    let v = kms.abs();
    if v > 0.0 && v < 0.01 {
        format!("{:.1} ม./วินาที", v * 1000.0)
    } else if v < 1.0 {
        format!("{:.0} ม./วินาที", v * 1000.0)
    } else if v < 0.1 * LIGHT {
        format!("{} กม./วินาที", if v < 100.0 { format!("{v:.1}") } else { commas(v) })
    } else {
        unit(big(v / LIGHT), "เท่าของแสง")
    }
}

pub fn duration(s: f64) -> String {
    let s = s.max(0.0);
    if s < 90.0 {
        format!("{s:.0} วินาที")
    } else if s < 5400.0 {
        format!("{:.0} นาที", s / 60.0)
    } else if s < 172_800.0 {
        format!("{:.1} ชั่วโมง", s / 3600.0)
    } else {
        format!("{} วัน", commas(s / 86400.0))
    }
}

/// เวลาสากล (UTC) ของวันจูเลียน
pub fn clock(jd: f64) -> String {
    let m = ((jd + 0.5).rem_euclid(1.0) * 1440.0) as u32;
    format!("{:02}:{:02}", m / 60, m % 60)
}
