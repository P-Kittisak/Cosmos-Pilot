//! สิ่งที่ผู้เล่นทำไปแล้ว เก็บเป็นข้อความบรรทัดเดียวในเบราว์เซอร์

use crate::missions::MISSIONS;
use crate::places::{PLACES, place, unlocks};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Progress {
    found: BTreeSet<&'static str>,
    pub mission: usize,
    pub step: usize,
    /// สถานที่ล่าสุดที่จอด
    pub at: String,
    /// เวลาเล่นรวม (วินาที)
    pub seconds: f64,
}

impl Progress {
    pub fn has(&self, slug: &str) -> bool {
        self.found.contains(slug)
    }

    /// คืน true ถ้าเพิ่งพบครั้งแรก
    pub fn find(&mut self, slug: &'static str) -> bool {
        self.found.insert(slug)
    }

    pub fn places(&self) -> usize {
        self.found.len()
    }

    pub fn topics(&self) -> BTreeSet<&'static str> {
        self.found.iter().filter_map(|s| place(s)).flat_map(unlocks).collect()
    }

    pub fn save(&self) -> String {
        let found: Vec<&str> = self.found.iter().copied().collect();
        format!("v1;{};{};{};{:.0};{}", self.mission, self.step, self.at, self.seconds, found.join(","))
    }

    /// อ่านข้อความที่บันทึกไว้ ส่วนที่อ่านไม่ออกใช้ค่าเริ่มต้น
    pub fn load(text: &str) -> Self {
        let f: Vec<&str> = text.split(';').collect();
        let [version, mission, step, at, seconds, found] = f[..] else { return Self::default() };
        if version != "v1" {
            return Self::default();
        }
        let mission = mission.parse::<usize>().unwrap_or(0).min(MISSIONS.len());
        let steps = MISSIONS.get(mission).map_or(1, |m| m.steps.len());
        Self {
            found: PLACES.iter().map(|p| p.slug).filter(|s| found.split(',').any(|x| x == *s)).collect(),
            mission,
            step: step.parse::<usize>().unwrap_or(0).min(steps - 1),
            at: place(at).map_or("", |p| p.slug).to_string(),
            seconds: seconds.parse().ok().filter(|s: &f64| s.is_finite() && *s >= 0.0).unwrap_or(0.0),
        }
    }
}
