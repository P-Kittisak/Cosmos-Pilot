//! เก็บความคืบหน้าและการตั้งค่าไว้ในเบราว์เซอร์เครื่องนี้เท่านั้น

use crate::engine::{Options, window};
use tg_sim::progress::Progress;

const SAVE: &str = "tg-save";
const OPTIONS: &str = "tg-options";
const FILM: &str = "tg-film";

fn read(key: &str) -> Option<String> {
    window().local_storage().ok().flatten()?.get_item(key).ok().flatten()
}

fn write(key: &str, value: &str) {
    // โหมดส่วนตัวหรือพื้นที่เต็ม: เล่นต่อได้แค่ไม่บันทึก
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.set_item(key, value);
    }
}

pub fn progress() -> Progress {
    read(SAVE).map(|s| Progress::load(&s)).unwrap_or_default()
}

pub fn keep_progress(p: &Progress) {
    write(SAVE, &p.save());
}

/// เคยเห็นคลิปแนะนำแล้ว
pub fn film_seen() -> bool {
    read(FILM).is_some()
}

pub fn keep_film_seen() {
    write(FILM, "1");
}

pub fn options() -> Options {
    let d = Options::default();
    let Some(text) = read(OPTIONS) else { return d };
    let f: Vec<f64> = text.split(',').map(|v| v.parse().unwrap_or(f64::NAN)).collect();
    let get = |i: usize, min: f64, max: f64, or: f64| {
        f.get(i).copied().filter(|v| v.is_finite()).map_or(or, |v| v.clamp(min, max))
    };
    Options {
        volume: get(0, 0.0, 1.0, d.volume.into()) as f32,
        invert: get(1, 0.0, 1.0, 0.0) > 0.5,
        sense: get(2, 0.4, 2.0, d.sense),
        tags: get(3, 0.0, 1.0, 1.0) > 0.5,
        quality: get(4, 0.0, 2.0, 0.0) as u8,
        chase: get(5, 0.0, 1.0, 0.0) > 0.5,
        every: get(6, 1.0, 6.0, 1.0) as u8,
        fps: get(7, 0.0, 1.0, 0.0) > 0.5,
        skin: get(8, 0.0, 255.0, 0.0) as u8,
    }
}

pub fn keep_options(o: &Options) {
    let b = |v: bool| v as u8;
    write(
        OPTIONS,
        &format!(
            "{:.2},{},{:.2},{},{},{},{},{},{}",
            o.volume,
            b(o.invert),
            o.sense,
            b(o.tags),
            o.quality,
            b(o.chase),
            o.every,
            b(o.fps),
            o.skin
        ),
    );
}
