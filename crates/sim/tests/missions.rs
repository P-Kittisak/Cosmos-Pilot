//! เล่นภารกิจตั้งแต่ต้นจนจบด้วยปุ่มเดียวกับที่ผู้เล่นมี

use tg_sim::missions::{Goal, MISSIONS};
use tg_sim::ship::Controls;
use tg_sim::world::{Event, World};

const DT: f64 = 1.0 / 30.0;

fn wait(w: &mut World, limit: f64, c: Controls, done: impl Fn(&World) -> bool) {
    let mut t = 0.0;
    while !done(w) {
        assert!(t < limit, "ภารกิจ {:?} ไม่จบใน {limit} วินาที", (w.progress.mission, w.progress.step));
        w.step(DT, &c);
        t += DT;
        for e in w.take_events() {
            if let Event::Lost(why) = e {
                panic!("เสียยานในภารกิจ {:?}: {why}", (w.progress.mission, w.progress.step));
            }
        }
    }
}

/// หันเข้าหา (1) หรือหันหนี (-1) เป้า แล้วเร่ง
fn dash(w: &mut World, sign: f64, throttle: f64) {
    let o = w.offset(w.target.unwrap());
    w.set_cruise(true);
    w.ship.face(-o * sign);
    w.ship.throttle = throttle;
}

#[test]
fn all_missions_can_be_finished_in_order_without_losing_the_ship() {
    let mut w = World::new(2461398.0);
    let idle = Controls::default();
    while let Some(m) = MISSIONS.get(w.progress.mission) {
        let key = (w.progress.mission, w.progress.step);
        let next = move |w: &World| (w.progress.mission, w.progress.step) != key;
        match m.steps[key.1].goal {
            Goal::Turn(_) => wait(&mut w, 20.0, Controls { yaw: 1.0, ..idle }, next),
            Goal::Throttle(_) => wait(&mut w, 10.0, Controls { throttle: 0.5, ..idle }, next),
            Goal::Halt => {
                w.ship.throttle = 0.0;
                wait(&mut w, 5.0, idle, next);
            }
            Goal::Scan(slug) => {
                w.go(slug).unwrap();
                wait(&mut w, 150.0, idle, |w| next(w) || (w.pilot.is_none() && w.warp.is_none()));
                if !next(&w) {
                    w.start_scan().unwrap();
                    wait(&mut w, 5.0, idle, next);
                }
            }
            Goal::Near("sun", _) => {
                dash(&mut w, 1.0, 0.4);
                wait(&mut w, 60.0, idle, next);
                dash(&mut w, -1.0, 1.0);
                wait(&mut w, 60.0, idle, |w| w.status.temp_k < 900.0);
            }
            Goal::Near(slug, _) => {
                w.go(slug).unwrap();
                wait(&mut w, 150.0, idle, next);
            }
            Goal::Float(_) => {
                w.set_assist(false);
                wait(&mut w, 20.0, idle, next);
                w.set_assist(true);
            }
            Goal::SlowClock(_) => {
                dash(&mut w, 1.0, 0.6);
                wait(&mut w, 60.0, idle, next);
                dash(&mut w, -1.0, 1.0);
                wait(&mut w, 60.0, idle, |w| w.status.clock_rate > 0.95);
            }
            Goal::Survive => {
                dash(&mut w, -1.0, 1.0);
                wait(&mut w, 60.0, idle, next);
            }
        }
    }
    assert!(w.status.hull > 30.0, "{}", w.status.hull);
}
