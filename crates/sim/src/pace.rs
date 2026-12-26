//! คุมอัตราภาพ: วัดความถี่ของจอ แล้วปรับความละเอียดให้วาดทันทุกรอบจอ (60–180 ภาพต่อวินาที)

/// เพดานที่ตั้งใจวาดให้ทัน จอที่เร็วกว่านี้ยังแสดงเร็วกว่าได้ถ้าเครื่องไหว
const BEST: f32 = 1.0 / 180.0;
/// ต่ำกว่านี้ถือว่าไม่ลื่น ยอมลดความคมชัดมากขึ้นเพื่อให้ถึง
const SMOOTH: f32 = 1.0 / 58.0;
/// ความละเอียดต่ำสุดที่ยอมแลกกับอัตราภาพที่สูงกว่า 60
const SOFT: f32 = 0.7;
/// ความละเอียดต่ำสุดที่ยอมแลกเพื่อให้ถึง 60
const HARD: f32 = 0.4;
/// ความละเอียดของระดับสูงสุด วาดใหญ่กว่าจอแล้วย่อลงจึงคมทุกขอบ
const SUPER: f32 = 1.5;
const WINDOW: f32 = 0.5;
const COMMON: [f32; 12] = [50.0, 60.0, 72.0, 75.0, 90.0, 100.0, 120.0, 144.0, 165.0, 180.0, 240.0, 360.0];

#[derive(Clone, Debug)]
pub struct Pace {
    /// ความละเอียดที่ใช้อยู่ 0.4–1 และ 1.5 เมื่อเลือกสูงสุด
    pub scale: f32,
    top: f32,
    fixed: bool,
    /// วาดทุกกี่รอบจอ
    every: u32,
    /// ช่วงเวลาระหว่างรอบของจอ (วินาที)
    refresh: f32,
    mean: f32,
    times: Vec<f32>,
    /// ลื่นติดต่อกันมากี่วินาที และต้องลื่นนานเท่าไรจึงลองเพิ่มความละเอียด
    good: f32,
    wait: f32,
    /// ความละเอียดก่อนลองเพิ่ม
    tried: Option<f32>,
    /// (เวลาต่อภาพ, ความละเอียด) ก่อนเริ่มลด
    before: Option<(f32, f32)>,
    /// ลดแล้วไม่ช่วย หยุดลองไปอีกกี่วินาที
    futile: f32,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            scale: 1.0,
            top: 1.0,
            fixed: false,
            every: 1,
            refresh: 1.0 / 60.0,
            mean: 1.0 / 60.0,
            times: Vec::new(),
            good: 0.0,
            wait: 3.0,
            tried: None,
            before: None,
            futile: 0.0,
        }
    }
}

/// ค่าเฉลี่ยโดยไม่นับภาพที่ช้าสุดหนึ่งในสิบ การสะดุดครั้งเดียวจึงไม่ทำให้ภาพเบลอลง
fn steady(sorted: &[f32]) -> f32 {
    let n = (sorted.len() * 9).div_ceil(10).max(1);
    sorted[..n].iter().sum::<f32>() / n as f32
}

impl Pace {
    /// ตั้งความถี่จอจากช่วงเวลาที่วัดตอนยังไม่ได้วาดอะไร
    pub fn learn(&mut self, mut gaps: Vec<f32>) {
        gaps.retain(|g| *g > 0.001 && *g < 0.1);
        if gaps.len() < 6 {
            return;
        }
        gaps.sort_by(f32::total_cmp);
        self.refresh = gaps[gaps.len() / 2];
        self.mean = self.refresh;
    }

    /// `quality` 0 อัตโนมัติ 1 ประหยัด 2 คมชัด 3 สูงสุด
    pub fn set(&mut self, quality: u8, every: u32) {
        self.top = match quality {
            1 => 0.6,
            3 => SUPER,
            _ => 1.0,
        };
        self.fixed = quality >= 2;
        self.scale = self.top;
        self.every = every.max(1);
        self.fresh();
    }

    /// ฉากเปลี่ยน ผลที่เคยลองไว้ใช้ไม่ได้แล้ว
    pub fn fresh(&mut self) {
        self.times.clear();
        (self.good, self.wait, self.futile) = (0.0, 3.0, 0.0);
        (self.tried, self.before) = (None, None);
    }

    /// ความถี่ของจอ (เฮิรตซ์) ปัดเข้าค่ามาตรฐานที่ใกล้ที่สุด
    pub fn hz(&self) -> f32 {
        let hz = 1.0 / self.refresh;
        COMMON.into_iter().find(|c| (hz / c - 1.0).abs() < 0.035).unwrap_or(hz.round())
    }

    /// อัตราภาพที่เลือกได้ (วาดทุกกี่รอบจอ, ภาพต่อวินาที) หารลงตัวเสมอ ภาพจึงเดินสม่ำเสมอ
    pub fn choices(&self) -> Vec<(u32, u32)> {
        let hz = self.hz();
        (1..=6).map(|n| (n, (hz / n as f32).round() as u32)).filter(|c| c.0 == 1 || c.1 >= 60).collect()
    }

    /// วาดทุกกี่รอบจอ ไม่ให้ต่ำกว่า 60 แม้ย้ายไปจอที่ช้ากว่า
    pub fn every(&self) -> u32 {
        self.choices().iter().map(|c| c.0).filter(|n| *n <= self.every).max().unwrap_or(1)
    }

    pub fn fps(&self) -> f32 {
        1.0 / self.mean
    }

    /// รับเวลาตั้งแต่ภาพก่อนหน้า (วินาที)
    pub fn frame(&mut self, gap: f32) {
        // สลับแท็บหรือเครื่องหลับ ไม่ใช่การวาดช้า
        if gap > 0.6 {
            self.times.clear();
            return;
        }
        self.times.push(gap.max(1e-4));
        let span: f32 = self.times.iter().sum();
        if span < WINDOW || self.times.len() < 6 {
            return;
        }
        let mut t = std::mem::take(&mut self.times);
        t.sort_by(f32::total_cmp);
        self.mean = steady(&t);
        // ย้ายไปจอที่เร็วกว่าเดิม
        let quick = t[t.len() / 2] / self.every() as f32;
        if quick < self.refresh * 0.9 && self.every() == 1 {
            self.refresh = quick;
        }
        t.clear();
        self.times = t;
        self.futile = (self.futile - span).max(0.0);
        if !self.fixed {
            self.adapt(span);
        }
    }

    fn adapt(&mut self, span: f32) {
        let goal = (self.refresh * self.every() as f32).max(BEST);
        let late = self.mean > goal * 1.12;
        let floor = if self.mean > SMOOTH { HARD } else { SOFT }.min(self.top);
        if late {
            self.good = 0.0;
            if let Some(old) = self.tried.take() {
                // เพิ่มแล้วไม่ไหว กลับค่าเดิมและรอนานขึ้นก่อนลองใหม่
                self.scale = old;
                self.wait = (self.wait * 2.0).min(240.0);
            } else if self.futile > 0.0 {
            } else if self.scale > floor + 0.001 {
                self.before.get_or_insert((self.mean, self.scale));
                self.scale = (self.scale * (goal / self.mean).sqrt().clamp(0.7, 0.93)).max(floor);
            } else if let Some((mean, scale)) = self.before.take()
                && self.mean > mean * 0.93
            {
                // ช้าเพราะอย่างอื่นที่ไม่ใช่การ์ดจอ เช่นโหมดประหยัดแบตเตอรี่ คืนความคมชัดให้
                self.scale = scale;
                self.futile = 30.0;
            }
            return;
        }
        self.before = None;
        self.good += span;
        if self.good > 2.0 && self.tried.take().is_some() {
            self.wait = 3.0;
        }
        if self.good >= self.wait && self.scale < self.top {
            self.tried = Some(self.scale);
            self.scale = (self.scale * 1.12).min(self.top);
            self.good = 0.0;
        }
    }
}
