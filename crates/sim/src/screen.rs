//! ทรงของจอและส่วนที่หน้าปัดบังอยู่ ตัวเลขต้องตรงกับ @media ใน style.css

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// คอมพิวเตอร์และแท็บเล็ต
    Wide,
    /// มือถือแนวตั้ง
    Tall,
    /// มือถือแนวนอน
    Short,
}

pub fn shape(w: f32, h: f32) -> Shape {
    if h <= 520.0 {
        Shape::Short
    } else if w <= 760.0 {
        Shape::Tall
    } else {
        Shape::Wide
    }
}

/// ช่วงแนวตั้งที่วางป้ายชื่อได้โดยไม่ทับหน้าปัด (บน, ล่าง) ล่างไม่น้อยกว่าบนเสมอ
pub fn band(w: f32, h: f32) -> (f32, f32) {
    let (top, dash) = match shape(w, h) {
        Shape::Wide => (66.0, 195.0),
        Shape::Tall => (66.0, 250.0),
        Shape::Short => (50.0, 145.0),
    };
    (top, (h - dash).max(top))
}

/// สัดส่วนของจอที่แผงโรงเก็บยานบัง (จากขวา, จากล่าง)
pub fn bay(w: f32, h: f32) -> (f32, f32) {
    match shape(w, h) {
        Shape::Tall => (0.0, 0.54),
        _ => ((400.0 / w.max(1.0)).min(0.5), 0.0),
    }
}
