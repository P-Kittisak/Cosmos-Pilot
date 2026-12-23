use tg_sim::screen::{Shape, band, bay, shape};

#[test]
fn phones_and_monitors_get_their_own_layout() {
    for (w, h, want) in [
        (360.0, 640.0, Shape::Tall),
        (430.0, 932.0, Shape::Tall),
        (640.0, 320.0, Shape::Short),
        (932.0, 430.0, Shape::Short),
        (820.0, 1180.0, Shape::Wide),
        (1920.0, 1080.0, Shape::Wide),
    ] {
        assert_eq!(shape(w, h), want, "{w}×{h}");
    }
}

#[test]
fn no_screen_size_breaks_the_labels() {
    // จอเตี้ยเคยทำให้ขอบล่างอยู่เหนือขอบบน แล้วเกมหยุดทั้งเกม
    for w in (2..2600).step_by(37) {
        for h in 2..1500 {
            let (w, h) = (w as f32, h as f32);
            let (top, floor) = band(w, h);
            assert!(top <= floor, "{w}×{h}");
            let (x, y) = bay(w, h);
            assert!((0.0..0.6).contains(&x) && (0.0..0.6).contains(&y));
        }
    }
}
