use glam::DVec3;
use tg_sim::ship::Controls;
use tg_sim::world::{Event, World};

const NOW: f64 = 2461398.0;
const IDLE: Controls = Controls { pitch: 0.0, yaw: 0.0, roll: 0.0, throttle: 0.0, boost: false };

fn run(w: &mut World, secs: f64, c: Controls) {
    for _ in 0..(secs * 60.0) as usize {
        w.step(1.0 / 60.0, &c);
    }
}

#[test]
fn starts_above_the_sunlit_earth() {
    let w = World::new(NOW);
    let b = &w.sys.bodies[w.ship.frame];
    assert_eq!(b.slug, "earth");
    let sun = -w.sys.pos(w.ship.frame, NOW).normalize();
    assert!(w.ship.pos.normalize().dot(sun) > 0.6);
    assert!(w.ship.off(-w.ship.pos) < 0.01, "ต้องหันหน้าเข้าหาโลก");
}

#[test]
fn assist_follows_throttle_and_stops() {
    let mut w = World::new(NOW);
    run(&mut w, 2.0, Controls { throttle: 0.5, ..IDLE });
    run(&mut w, 6.0, IDLE);
    let fast = w.ship.vel.length();
    assert!(fast > 5.0, "{fast}");
    w.ship.throttle = 0.0;
    run(&mut w, 10.0, IDLE);
    assert!(w.ship.vel.length() < fast * 0.01);
}

#[test]
fn turning_right_moves_the_nose_right() {
    let mut w = World::new(NOW);
    let right = w.ship.att * DVec3::X;
    run(&mut w, 0.5, Controls { yaw: 1.0, ..IDLE });
    assert!(w.ship.fwd().dot(right) > 0.1);
    let up = w.ship.up();
    run(&mut w, 0.5, Controls { pitch: 1.0, ..IDLE });
    assert!(w.ship.fwd().dot(up) > 0.05);
}

#[test]
fn without_assist_the_ship_keeps_drifting() {
    let mut w = World::new(NOW);
    w.ship.throttle = 1.0;
    run(&mut w, 5.0, IDLE);
    w.set_assist(false);
    w.ship.throttle = 0.0;
    let before = w.ship.vel;
    run(&mut w, 3.0, IDLE);
    assert!(w.ship.vel.distance(before) < before.length() * 0.05);
}

#[test]
fn circular_orbit_stays_circular() {
    let mut w = World::new(NOW);
    w.set_assist(false);
    let r: f64 = 6371.0 + 400.0;
    w.ship.pos = DVec3::X * r;
    w.ship.vel = DVec3::NEG_Z * (398_600.44 / r).sqrt();
    w.set_rate(100.0);
    // หนึ่งรอบราว 92.4 นาที
    let mut angle = 0.0;
    let mut last = w.ship.pos;
    for _ in 0..(60.0 * 5544.0 / 100.0) as usize {
        w.step(1.0 / 60.0, &IDLE);
        angle += last.angle_between(w.ship.pos);
        last = w.ship.pos;
        assert!((w.ship.pos.length() / r - 1.0).abs() < 0.01, "รัศมี {}", w.ship.pos.length());
    }
    assert!((angle / std::f64::consts::TAU - 1.0).abs() < 0.02, "โคจรได้ {angle} เรเดียน");
}

#[test]
fn a_frozen_tab_cannot_push_the_ship_through_earth() {
    let mut w = World::new(NOW);
    w.set_cruise(true);
    w.ship.throttle = 1.0;
    for _ in 0..400 {
        w.step(5.0, &IDLE);
        let i = w.sys.find("earth").unwrap();
        assert!(w.offset(i).length() > 6371.0 || w.dead());
    }
    w.step(f64::NAN, &IDLE);
    assert!(w.ship.pos.is_finite());
}

#[test]
fn hitting_the_ground_fast_loses_the_ship_then_restores_it() {
    let mut w = World::new(NOW);
    w.set_assist(false);
    w.ship.vel = -w.ship.pos.normalize() * 400.0;
    let mut lost = false;
    for _ in 0..60 * 60 {
        w.step(1.0 / 60.0, &IDLE);
        lost |= w.take_events().iter().any(|e| matches!(e, Event::Lost(_)));
    }
    assert!(lost && !w.dead());
    assert!(w.ship.pos.length() > 6371.0 * 3.0 && w.status.hull == 100.0);
}

#[test]
fn changing_frames_does_not_move_the_ship() {
    let mut w = World::new(NOW);
    w.set_cruise(true);
    w.ship.throttle = 1.0;
    w.ship.face(w.ship.pos);
    let (mut last, mut changes) = (w.ship.frame, 0);
    for _ in 0..60 * 25 {
        let before = w.ship_pos();
        let speed = w.top_speed().max(w.ship.vel.length());
        w.step(1.0 / 60.0, &IDLE);
        let moved = w.ship_pos().distance(before);
        assert!(moved < speed * 0.05 + 40.0, "กระโดด {moved} กม. ที่ความเร็ว {speed}");
        if w.ship.frame != last {
            (last, changes) = (w.ship.frame, changes + 1);
        }
    }
    let (n, c) = w.clearance();
    assert!(changes > 0, "ไม่เคยเปลี่ยนกรอบ {:?} ใกล้ {} {c}", w.ship, w.sys.bodies[n].slug);
}

#[test]
fn time_acceleration_stops_before_a_moon_arrives() {
    let mut w = World::new(NOW);
    let (j, io) = (w.sys.find("jupiter").unwrap(), w.sys.find("io").unwrap());
    // จอดขวางทางของไอโอล่วงหน้าหกชั่วโมง
    w.ship.frame = j;
    w.ship.pos = w.sys.pos(io, NOW + 0.25) - w.sys.pos(j, NOW + 0.25);
    w.set_rate(10_000.0);
    let mut warned = false;
    for _ in 0..60 * 5 {
        w.step(1.0 / 60.0, &IDLE);
        assert!(!w.dead());
        warned |= w.take_events().iter().any(|e| matches!(e, Event::Notice(_)));
    }
    assert!(warned && w.rate == 1.0);
    assert!(w.offset(io).length() > w.sys.bodies[io].radius);
}

#[test]
fn time_runs_fast_beside_a_moon_that_hugs_its_planet() {
    let mut w = World::new(NOW);
    let phobos = w.sys.find("phobos").unwrap();
    w.ship.frame = phobos;
    w.ship.pos = glam::dvec3(40.0, 0.0, 0.0);
    w.set_rate(10_000.0);
    // โฟบอสโคจรรอบละ 7.65 ชั่วโมง
    for _ in 0..60 * 4 {
        w.step(1.0 / 60.0, &IDLE);
    }
    assert!(w.rate == 10_000.0 && !w.dead());
    assert!((w.offset(phobos).length() - 40.0).abs() < 1.0);
}
