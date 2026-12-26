//! จำลองเครื่องและจอหลายแบบ แล้วดูว่าอัตราภาพลงเอยที่ไหน

use tg_sim::pace::Pace;

/// เล่น `secs` วินาทีบนจอ `hz` กับเครื่องที่วาดเต็มความละเอียดใช้ `gpu` ms และงานอื่นคงที่ `cpu` ms
fn play(p: &mut Pace, hz: f32, gpu: f32, cpu: f32, secs: f32) -> (f32, usize) {
    let (mut t, mut frames, mut changes, mut last) = (0.0, 0, 0, p.scale);
    while t < secs {
        let need = (gpu * p.scale * p.scale).max(cpu) / 1000.0;
        let gap = need.max(p.every() as f32 / hz);
        p.frame(gap);
        t += gap;
        frames += 1;
        changes += (p.scale != last) as usize;
        last = p.scale;
    }
    (frames as f32 / t, changes)
}

fn on(hz: f32) -> Pace {
    let mut p = Pace::default();
    p.learn(vec![1.0 / hz; 20]);
    p.set(0, 1);
    p
}

#[test]
fn a_strong_machine_fills_every_refresh_at_full_sharpness() {
    for hz in [60.0, 120.0, 144.0, 180.0, 240.0] {
        let mut p = on(hz);
        let (fps, changes) = play(&mut p, hz, 2.0, 1.0, 20.0);
        assert!(fps > hz * 0.98 && changes == 0 && p.scale == 1.0, "{hz}: {fps}");
        assert_eq!(p.hz(), hz);
    }
}

#[test]
fn a_middling_machine_trades_some_sharpness_for_180() {
    let mut p = on(180.0);
    play(&mut p, 180.0, 9.0, 1.0, 10.0);
    let (fps, _) = play(&mut p, 180.0, 9.0, 1.0, 20.0);
    assert!(fps > 165.0 && (0.7..0.85).contains(&p.scale), "{fps} {}", p.scale);
}

#[test]
fn a_weak_machine_still_reaches_60() {
    for hz in [60.0, 144.0, 180.0] {
        let mut p = on(hz);
        play(&mut p, hz, 60.0, 4.0, 15.0);
        let (fps, _) = play(&mut p, hz, 60.0, 4.0, 20.0);
        assert!(fps > 57.0, "{hz}: {fps} {}", p.scale);
    }
}

#[test]
fn sharpness_does_not_flicker_once_settled() {
    let mut p = on(180.0);
    play(&mut p, 180.0, 9.0, 1.0, 60.0);
    let (_, changes) = play(&mut p, 180.0, 9.0, 1.0, 120.0);
    assert!(changes <= 6, "{changes}");
}

#[test]
fn sharpness_returns_when_the_scene_gets_lighter() {
    let mut p = on(180.0);
    play(&mut p, 180.0, 60.0, 1.0, 15.0);
    assert!(p.scale < 0.7);
    play(&mut p, 180.0, 2.0, 1.0, 60.0);
    assert_eq!(p.scale, 1.0);
}

#[test]
fn a_battery_saver_does_not_blur_the_picture_for_nothing() {
    let mut p = on(144.0);
    // เบราว์เซอร์คุมไว้ที่ 60 ไม่ว่าจะวาดเบาแค่ไหน
    play(&mut p, 144.0, 1.0, 16.7, 20.0);
    assert_eq!(p.scale, 1.0);
}

#[test]
fn one_hitch_changes_nothing() {
    let mut p = on(180.0);
    play(&mut p, 180.0, 2.0, 1.0, 3.0);
    p.frame(0.13);
    p.frame(0.03);
    play(&mut p, 180.0, 2.0, 1.0, 3.0);
    assert_eq!(p.scale, 1.0);
}

#[test]
fn choices_divide_the_refresh_evenly_and_stay_at_60_or_more() {
    let fps = |hz| on(hz).choices().into_iter().map(|c| c.1).collect::<Vec<_>>();
    assert_eq!(fps(180.0), [180, 90, 60]);
    assert_eq!(fps(144.0), [144, 72]);
    assert_eq!(fps(120.0), [120, 60]);
    assert_eq!(fps(60.0), [60]);
    let mut p = on(180.0);
    p.set(0, 3);
    let (got, _) = play(&mut p, 180.0, 2.0, 1.0, 10.0);
    assert!((59.0..61.0).contains(&got) && p.scale == 1.0, "{got}");
}

#[test]
fn chosen_levels_never_change_by_themselves() {
    for (quality, scale) in [(2, 1.0), (3, 1.5)] {
        let mut p = on(60.0);
        p.set(quality, 1);
        let (_, changes) = play(&mut p, 60.0, 40.0, 1.0, 15.0);
        assert!(changes == 0 && p.scale == scale, "ระดับ {quality}: {}", p.scale);
    }
    // กลับไปอัตโนมัติแล้วต้องลดได้อีก และไม่ค้างที่ความละเอียดเกินจอ
    let mut p = on(60.0);
    p.set(3, 1);
    p.set(0, 1);
    play(&mut p, 60.0, 40.0, 1.0, 15.0);
    assert!(p.scale < 1.0, "{}", p.scale);
}
