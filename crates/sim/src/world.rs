//! โลกของเกม: เวลา ยาน เป้าหมาย การเดินทาง และผลที่เกิดขึ้นในแต่ละก้าว

use crate::bodies::{Kind, System};
use crate::hazard::{self, Alarm, Status};
use crate::missions::Tracker;
use crate::places::{Group, PLACES, Place, SOLAR, place, system};
use crate::progress::Progress;
use crate::ship::{Controls, Ship, facing};
use glam::{DQuat, DVec3, dvec3};

/// โหมดเร่ง: ต่อวินาทีเดินทางได้กี่ส่วนของระยะห่างจากผิวดาวที่ใกล้ที่สุด
const CRUISE: f64 = 0.4;
/// เพดานความเร็วโหมดปกติ (กม./วินาที)
const NORMAL_MAX: f64 = 60.0;
pub const SPOOL: f64 = 2.5;
pub const TUNNEL: f64 = 3.5;
pub const SCAN_TIME: f64 = 2.4;
pub const RATES: [f64; 6] = [1.0, 10.0, 100.0, 1000.0, 10_000.0, 100_000.0];
/// ปิดระบบช่วยแล้วต้องคำนวณวงโคจรจริง จึงเร่งเวลาได้จำกัด
const FREE_RATE: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Arrived(&'static str),
    Found { place: &'static Place, new: bool },
    StepDone,
    MissionDone(usize),
    Lost(&'static str),
    Restored,
    WarpStart,
    WarpEnd,
    Notice(&'static str),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Turn,
    Fly,
    Face,
}

#[derive(Clone, Copy, Debug)]
pub struct Pilot {
    pub to: usize,
    pub phase: Phase,
    /// ด้านของเป้าที่จะไปจอด
    side: DVec3,
    stop: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct Warp {
    pub to: &'static Place,
    pub t: f64,
    jumped: bool,
}

impl Warp {
    pub fn in_tunnel(&self) -> bool {
        self.t >= SPOOL
    }
}

#[derive(Clone, Copy)]
struct Safe {
    system: &'static str,
    moment: Option<&'static Place>,
    ship: Ship,
    jd: f64,
}

pub struct World {
    pub sys: System,
    /// ชื่อระบบที่อยู่ตอนนี้
    pub at: &'static str,
    /// เหตุการณ์ตามวันจริงที่กำลังดู
    pub moment: Option<&'static Place>,
    pub jd: f64,
    /// วันจูเลียนจริงตอนเปิดเกม
    pub today: f64,
    pub rate: f64,
    /// วินาทีนับจากมาถึงระบบนี้
    pub site_t: f64,
    pub ship: Ship,
    pub target: Option<usize>,
    pub pilot: Option<Pilot>,
    pub warp: Option<Warp>,
    pub status: Status,
    /// ความคืบหน้าการสแกน (วัตถุ, 0–1)
    pub scan: Option<(usize, f64)>,
    pub progress: Progress,
    pub tracker: Tracker,
    /// เวลาบนโลกเดินนำนาฬิกายานกี่วินาที
    pub ahead: f64,
    dead: Option<f64>,
    safe: Safe,
    /// อัตราเร็วโหมดเร่งที่ไต่ขึ้นมาแล้ว
    pace: f64,
    /// ทิศที่กำลังเคลื่อนในโหมดเร่ง ตามหลังหัวยานเล็กน้อย
    drift: DVec3,
    offsets: Vec<DVec3>,
    events: Vec<Event>,
}

impl World {
    pub fn new(jd: f64) -> Self {
        Self::resume(jd, Progress::default())
    }

    pub fn resume(jd: f64, progress: Progress) -> Self {
        let ship = Ship {
            frame: 0,
            pos: DVec3::ZERO,
            vel: DVec3::ZERO,
            att: DQuat::IDENTITY,
            spin: DVec3::ZERO,
            throttle: 0.0,
            assist: true,
            cruise: false,
        };
        let mut w = Self {
            sys: System::solar(),
            at: SOLAR,
            moment: None,
            jd,
            today: jd,
            rate: 1.0,
            site_t: 0.0,
            ship,
            target: None,
            pilot: None,
            warp: None,
            status: Status::default(),
            scan: None,
            tracker: Tracker::default(),
            ahead: 0.0,
            dead: None,
            safe: Safe { system: SOLAR, moment: None, ship, jd },
            pace: 0.0,
            drift: DVec3::NEG_Z,
            offsets: Vec::new(),
            events: Vec::new(),
            progress,
        };
        let start = place(&w.progress.at).filter(|p| p.moment.is_none()).or_else(|| place("earth"));
        if let Some(p) = start {
            w.arrive(p);
        }
        w
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn dead(&self) -> bool {
        self.dead.is_some()
    }

    /// ตำแหน่งยานเทียบกับศูนย์กลางระบบ
    pub fn ship_pos(&self) -> DVec3 {
        self.sys.pos(self.ship.frame, self.jd) + self.ship.pos
    }

    /// ตำแหน่งยานเทียบกับวัตถุ `i` (คงความละเอียดไว้เมื่ออยู่ใกล้)
    pub fn offset(&self, i: usize) -> DVec3 {
        if i == self.ship.frame {
            self.ship.pos
        } else {
            self.sys.pos(self.ship.frame, self.jd) - self.sys.pos(i, self.jd) + self.ship.pos
        }
    }

    /// วัตถุที่ผิวอยู่ใกล้ที่สุดกับระยะ (กม.)
    pub fn clearance(&self) -> (usize, f64) {
        (0..self.sys.bodies.len())
            .map(|i| (i, self.sys.clearance(i, self.offset(i))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((0, 1.0))
    }

    /// สถานที่ของวัตถุในระบบปัจจุบัน
    pub fn place_of(&self, i: usize) -> Option<&'static Place> {
        place(self.sys.bodies[i].slug)
    }

    fn stop_of(&self, i: usize) -> f64 {
        self.place_of(i).map_or(3.6, |p| p.stop)
    }

    /// ความเร็วที่คันเร่งเต็มให้ได้ตอนนี้ (กม./วินาที)
    pub fn top_speed(&self) -> f64 {
        let clear = self.clearance().1.max(0.0);
        if self.ship.cruise { clear * CRUISE * self.status.drive } else { normal_top(clear) }
    }

    pub fn can_cruise_only(&self) -> bool {
        !self.sys.bodies[0].solid()
    }

    pub fn set_assist(&mut self, on: bool) {
        self.ship.assist = on;
        if !on {
            self.rate = self.rate.min(FREE_RATE);
            self.set_cruise(false);
            self.pilot = None;
        }
    }

    pub fn set_cruise(&mut self, on: bool) {
        let on = on || self.can_cruise_only();
        if on == self.ship.cruise {
            return;
        }
        self.ship.cruise = on;
        if on {
            self.ship.assist = true;
            self.rate = 1.0;
            self.pace = self.ship.vel.length();
            self.drift = self.ship.fwd();
        } else {
            let cap = normal_top(self.clearance().1.max(0.0));
            self.ship.vel = self.ship.vel.clamp_length_max(cap);
        }
    }

    pub fn set_rate(&mut self, rate: f64) {
        let limit = if self.ship.assist { RATES[RATES.len() - 1] } else { FREE_RATE };
        self.rate = rate.clamp(1.0, limit);
        if self.rate > 1.0 {
            self.stop_pilot();
            self.ship.throttle = if self.ship.assist { 0.0 } else { self.ship.throttle };
            self.set_cruise(false);
        }
    }

    /// ตั้งวันที่ ยานยังอยู่ข้างดาวดวงเดิม
    pub fn set_date(&mut self, jd: f64) {
        self.jd = jd;
        self.moment = None;
        self.rate = 1.0;
        self.stop_pilot();
    }

    pub fn stop_pilot(&mut self) {
        if self.pilot.take().is_some() {
            self.ship.throttle = 0.0;
        }
    }

    /// เดินทางไปสถานที่: บินไปเองถ้าอยู่ในระบบเดียวกัน ไม่เช่นนั้นวาร์ป
    pub fn go(&mut self, slug: &str) -> Result<(), &'static str> {
        let p = place(slug).ok_or("ไม่รู้จักจุดหมายนี้")?;
        if self.dead.is_some() {
            return Err("กำลังกู้ยาน รอสักครู่");
        }
        if self.warp.is_some_and(|w| w.in_tunnel()) {
            return Err("กำลังวาร์ปอยู่ เลือกใหม่ได้เมื่อถึงแล้ว");
        }
        let finished = hazard::blast(self.sys.bodies[0].slug, self.site_t).is_some();
        if p.moment.is_none() && p.system == self.at && !(finished && p.slug == self.at) {
            self.warp = None;
            self.target = self.sys.find(slug);
            return self.engage();
        }
        if self.status.drive <= 0.0 {
            return Err("ใกล้หลุมดำเกินไป เครื่องวาร์ปไม่ทำงาน");
        }
        self.stop_pilot();
        self.rate = 1.0;
        self.scan = None;
        match &mut self.warp {
            Some(w) => w.to = p,
            None => {
                self.warp = Some(Warp { to: p, t: 0.0, jumped: false });
                self.events.push(Event::WarpStart);
            }
        }
        Ok(())
    }

    /// ยกเลิกวาร์ปได้ตอนยังชาร์จอยู่
    pub fn cancel_warp(&mut self) {
        if self.warp.is_some_and(|w| !w.in_tunnel()) {
            self.warp = None;
        }
    }

    /// บินอัตโนมัติไปยังเป้าที่เลือก
    pub fn engage(&mut self) -> Result<(), &'static str> {
        let to = self.target.ok_or("ยังไม่ได้เลือกเป้าหมาย")?;
        if self.dead.is_some() || self.warp.is_some() {
            return Err("ตอนนี้บินอัตโนมัติไม่ได้");
        }
        let stop = self.stop_of(to) * self.sys.bodies[to].radius;
        let away = self.offset(to).normalize_or(DVec3::Z);
        let sunlit = if self.sys.bodies[to].parent.is_some() {
            (away * 0.7 - self.sys.pos(to, self.jd).normalize_or_zero()).normalize_or(away)
        } else {
            away
        };
        self.rate = 1.0;
        self.scan = None;
        self.ship.assist = true;
        // จอดอยู่ใกล้เป้าแล้วแค่หันไปหา ไม่ต้องบินอ้อมไปจุดจอดใหม่
        let parked = (0.5..1.6).contains(&(self.offset(to).length() / stop));
        let phase = if parked { Phase::Face } else { Phase::Turn };
        self.pilot = Some(Pilot { to, phase, side: sunlit, stop });
        Ok(())
    }

    /// เวลาที่เหลือโดยประมาณของการบินอัตโนมัติ (วินาที) ความเร็วโตและลดแบบทวีคูณตามระยะห่างจากดาว
    pub fn eta(&self) -> Option<f64> {
        let p = self.pilot?;
        let goal = (self.offset(p.to) - p.side * p.stop).length();
        let clear = self.clearance().1.max(self.sys.bodies[self.ship.frame].radius * 0.01);
        let out = (goal * 0.5 / clear).max(1.0).ln();
        let near = (goal.min(clear.max(goal * 0.5)) / (p.stop * 0.04)).max(1.0).ln();
        let turn = if p.phase == Phase::Turn { 2.5 } else { 0.0 };
        Some(turn + (out + near) / CRUISE + 1.0)
    }

    /// วัตถุที่สแกนได้จากตรงนี้ เลือกเป้าก่อน แล้วจึงเลือกดวงที่ยังไม่เคยสแกน
    pub fn scannable(&self) -> Option<usize> {
        if self.warp.is_some() || self.dead.is_some() {
            return None;
        }
        let ok = |i: usize| self.in_scan_range(i);
        if let Some(t) = self.target.filter(|t| ok(*t)) {
            return Some(t);
        }
        let fresh = |i: usize| !self.progress.has(self.sys.bodies[i].slug);
        (0..self.sys.bodies.len()).filter(|i| self.place_of(*i).is_some() && ok(*i)).min_by(|a, b| {
            let far = |i: usize| self.offset(i).length() / self.sys.bodies[i].radius;
            fresh(*b).cmp(&fresh(*a)).then(far(*a).total_cmp(&far(*b)))
        })
    }

    fn in_scan_range(&self, i: usize) -> bool {
        let (b, o) = (&self.sys.bodies[i], self.offset(i));
        let d = o.length();
        if b.kind == Kind::Shell {
            return true;
        }
        let near = d < b.radius * (self.stop_of(i) * 1.7).max(9.0) || self.moment_sees(i);
        near && self.ship.off(-o) < 0.45 + (b.radius / d.max(b.radius)).asin()
    }

    fn moment_sees(&self, i: usize) -> bool {
        self.moment
            .and_then(|p| p.moment)
            .is_some_and(|m| m.look == self.sys.bodies[i].slug && self.offset(i).length() < m.dist * 1.6)
    }

    pub fn start_scan(&mut self) -> Result<(), &'static str> {
        if self.scan.is_some() {
            return Ok(());
        }
        let i = self.scannable().ok_or("ยังไม่มีอะไรในระยะสแกน เลือกเป้าแล้วใช้ ไปหาเป้า ให้ยานพาไปจอดใกล้ๆ")?;
        self.scan = Some((i, 0.0));
        Ok(())
    }

    /// เดินเวลาเกมไป `dt` วินาทีจริง เฟรมที่ยาวผิดปกติ (สลับแท็บ เครื่องค้าง) ถูกตัดให้สั้น
    pub fn step(&mut self, dt: f64, c: &Controls) {
        let dt = if dt.is_finite() { dt.clamp(0.0, 0.25) } else { 0.0 };
        let n = (dt / 0.02).ceil().max(1.0);
        for _ in 0..n as usize {
            self.tick(dt / n, c);
        }
    }

    fn tick(&mut self, h: f64, c: &Controls) {
        self.progress.seconds += h;
        if let Some(t) = &mut self.dead {
            *t += h;
            if *t > 3.5 {
                self.restore();
            }
            return;
        }
        self.site_t += h;
        if self.tick_warp(h) {
            self.ship.turn(&Controls::default(), h);
            return;
        }
        if self.pilot.is_some() && c.steering() > 0.3 {
            self.pilot = None;
            self.ship.throttle = self.ship.throttle.min(0.5);
            self.events.push(Event::Notice("ปลดการบินอัตโนมัติ คุณบังคับเองแล้ว"));
        }
        let cap = self.tick_pilot(h);
        if self.pilot.is_none() {
            self.ship.turn(c, h);
            self.ship.throttle = (self.ship.throttle + c.throttle * h).clamp(-0.25, 1.0);
        }
        self.fly(h, c.boost, cap);
        self.jd += h * self.rate / 86400.0;
        self.offsets.clear();
        for i in 0..self.sys.bodies.len() {
            let o = self.offset(i);
            self.offsets.push(o);
        }
        self.touch();
        if self.dead.is_some() {
            return;
        }
        self.change_frame();
        self.guard_rate();
        self.suffer(h);
        self.tick_scan(h);
        self.tick_missions(c, h);
    }

    /// คืน true ขณะอยู่ในอุโมงค์
    fn tick_warp(&mut self, h: f64) -> bool {
        let Some(w) = &mut self.warp else { return false };
        w.t += h;
        if !w.in_tunnel() {
            return false;
        }
        let (to, t) = (w.to, w.t);
        if t >= SPOOL + TUNNEL * 0.5 && !w.jumped {
            w.jumped = true;
            self.arrive(to);
        }
        if t >= SPOOL + TUNNEL {
            self.warp = None;
            self.events.push(Event::WarpEnd);
            self.events.push(Event::Arrived(to.slug));
        }
        true
    }

    /// วางยานที่จุดจอดของสถานที่
    fn arrive(&mut self, p: &'static Place) {
        self.load(p.system);
        self.moment = None;
        if let Some(m) = p.moment {
            self.jd = m.jd;
            self.moment = Some(p);
            let i = self.sys.find(m.near).unwrap_or(0);
            let to_sun = -self.sys.pos(i, self.jd).normalize_or(DVec3::X);
            let tilt = DQuat::from_axis_angle(DVec3::Y, m.angle.to_radians());
            // จันทรุปราคามองจากฝั่งโลกซึ่งเป็นด้านเดียวกับดวงอาทิตย์
            self.ship.frame = i;
            self.ship.pos = (tilt * to_sun + DVec3::Y * 0.12).normalize() * m.dist;
            self.target = self.sys.find(m.look);
        } else {
            let i = self.sys.find(p.slug).unwrap_or(0);
            let b = &self.sys.bodies[i];
            let side = if b.parent.is_some() {
                let to_sun = -self.sys.pos(i, self.jd).normalize_or(DVec3::X);
                DQuat::from_rotation_y(0.6) * to_sun + DVec3::Y * 0.15
            } else {
                match p.group {
                    Group::Galaxies | Group::Universe => dvec3(0.35, 0.5, 1.0),
                    _ => dvec3(0.35, 0.2, 1.0),
                }
            };
            self.ship.frame = i;
            self.ship.pos = side.normalize() * b.radius * p.stop;
            self.target = Some(i);
        }
        self.ship.vel = DVec3::ZERO;
        self.ship.throttle = 0.0;
        self.ship.cruise = self.can_cruise_only();
        self.ship.assist = true;
        self.pace = 0.0;
        self.site_t = 0.0;
        self.rate = 1.0;
        self.pilot = None;
        self.scan = None;
        let look = self.target.map_or(self.ship.pos, |t| self.offset(t));
        self.ship.face(-look);
        self.status = Status { hull: self.status.hull, ..Status::default() };
        if p.moment.is_none() {
            self.progress.at = p.slug.to_string();
        }
        self.keep_safe();
    }

    fn load(&mut self, slug: &'static str) {
        if let Some(s) = system(slug) {
            // ออกจากระบบสุริยะแล้วกลับมา หรือออกจากเหตุการณ์ ให้กลับมาเป็นวันนี้
            if self.moment.is_some() || self.at != slug {
                self.jd = self.today + self.progress.seconds / 86400.0;
            }
            self.sys = s;
            self.at = slug;
            self.ship.frame = 0;
            self.target = None;
        }
    }

    fn keep_safe(&mut self) {
        self.safe = Safe { system: self.at, moment: self.moment, ship: self.ship, jd: self.jd };
        self.safe.ship.vel = DVec3::ZERO;
        self.safe.ship.throttle = 0.0;
    }

    fn lose(&mut self, why: &'static str) {
        self.dead = Some(0.0);
        self.warp = None;
        self.pilot = None;
        self.scan = None;
        self.rate = 1.0;
        self.events.push(Event::Lost(why));
    }

    fn restore(&mut self) {
        let s = self.safe;
        self.load(s.system);
        self.moment = s.moment;
        self.jd = s.jd;
        self.ship = s.ship;
        self.ship.spin = DVec3::ZERO;
        self.target = Some(self.ship.frame);
        self.status = Status::default();
        self.site_t = 0.0;
        self.pace = 0.0;
        self.dead = None;
        self.events.push(Event::Restored);
    }

    /// คืนเพดานความเร็วเมื่อกำลังเข้าใกล้จุดจอด
    fn tick_pilot(&mut self, h: f64) -> Option<f64> {
        let mut p = self.pilot?;
        let to_target = -self.offset(p.to);
        let goal = to_target + p.side * p.stop;
        let cap;
        match p.phase {
            Phase::Turn | Phase::Fly => {
                let aim = self.avoid(goal);
                let c = self.ship.steer_to(aim.normalize_or(DVec3::NEG_Z));
                self.ship.turn(&c, h);
                let off = self.ship.off(aim);
                if p.phase == Phase::Turn {
                    self.ship.throttle = 0.0;
                    if off < 0.15 {
                        p.phase = Phase::Fly;
                        self.set_cruise(true);
                    }
                } else {
                    self.ship.throttle = if off < 0.4 { 1.0 } else { 0.25 };
                }
                cap = Some(goal.length() * 1.3);
                if goal.length() < p.stop * 0.04 {
                    p.phase = Phase::Face;
                }
            }
            Phase::Face => {
                self.ship.throttle = 0.0;
                cap = Some(0.0);
                self.ship.turn(&self.ship.steer_to(to_target.normalize_or(DVec3::NEG_Z)), h);
                if self.ship.off(to_target) < 0.03 {
                    self.set_cruise(false);
                    self.pilot = None;
                    self.ship.vel = DVec3::ZERO;
                    let slug = self.sys.bodies[p.to].slug;
                    if self.moment.is_none() {
                        self.progress.at = slug.to_string();
                    }
                    self.keep_safe();
                    self.events.push(Event::Arrived(slug));
                    return cap;
                }
            }
        }
        self.pilot = Some(p);
        cap
    }

    /// เล็งอ้อมวัตถุที่ขวางเส้นตรงไปยัง `goal` ทุกค่าเทียบกับยาน
    fn avoid(&self, goal: DVec3) -> DVec3 {
        let mut best: Option<(f64, DVec3)> = None;
        let len2 = goal.length_squared().max(1e-12);
        for (i, b) in self.sys.bodies.iter().enumerate().filter(|(_, b)| b.solid()) {
            let c = -self.offset(i);
            let hot = if let Kind::Star(k) = b.kind { 0.62 * (k / hazard::HEAT_LIMIT).powi(2) } else { 0.0 };
            let mut guard = b.radius * (b.bulk * 1.4).max(b.ring * 1.12).max(hot);
            if let Some(p) = self.pilot.filter(|p| p.to == i) {
                guard = guard.min(p.stop * 0.8);
            }
            let t = c.dot(goal) / len2;
            if !(0.0..1.0).contains(&t) {
                continue;
            }
            let miss = goal * t - c;
            if miss.length() < guard && best.is_none_or(|b| t < b.0) {
                let out = miss.normalize_or(goal.cross(DVec3::Y).normalize_or(DVec3::X));
                best = Some((t, c + out * guard * 1.35));
            }
        }
        best.map_or(goal, |b| b.1)
    }

    fn fly(&mut self, h: f64, boost: bool, cap: Option<f64>) {
        let (near, clear) = self.clearance();
        let clear = clear.max(self.sys.bodies[near].radius * 1e-4);
        let fwd = self.ship.fwd();
        let s = &mut self.ship;
        if s.cruise {
            // ใกล้วัตถุเล็กเพิ่มอัตราให้ถึงในเวลาใกล้เคียงกัน
            let mut k = CRUISE * if boost || cap.is_some() && clear < 3000.0 { 2.0 } else { 1.0 };
            k *= self.status.drive;
            let want = s.throttle.max(-0.1) * k * clear;
            let want = cap.map_or(want, |c| want.min(c));
            self.pace = if want > self.pace { want.min(self.pace.max(clear * 0.004) * (3.0 * h).exp()) } else { want };
            let gap = self.drift.angle_between(fwd);
            self.drift = self.drift.rotate_towards(fwd, gap * (1.0 - (-h / 0.3).exp())).normalize_or(fwd);
            s.vel = self.drift * self.pace;
            s.pos += s.vel * h;
        } else if s.assist {
            let want = fwd * s.throttle * normal_top(clear) * if boost { 2.0 } else { 1.0 };
            s.vel += (want - s.vel) * (1.0 - (-h / 1.2).exp());
            s.pos += s.vel * h;
        } else {
            let gm = self.sys.bodies[s.frame].gm;
            let push = fwd * s.throttle * thrust(clear) * if boost { 2.0 } else { 1.0 };
            let span = h * self.rate;
            // ก้าวสั้นพอเทียบกับคาบวงโคจรตรงนั้น
            let swing = (s.pos.length().powi(3) / gm.max(1e-12)).sqrt();
            let n = (span / (swing * 0.02)).ceil().clamp(1.0, 500.0);
            let d = span / n;
            let pull = |p: DVec3| -p * gm / p.length().max(1e-6).powi(3) + push;
            for _ in 0..n as usize {
                s.vel += pull(s.pos) * d * 0.5;
                s.pos += s.vel * d;
                s.vel += pull(s.pos) * d * 0.5;
                if self.sys.bodies[s.frame].solid() && s.pos.length() < self.sys.bodies[s.frame].radius {
                    break;
                }
            }
        }
        let b = &self.sys.bodies[self.ship.frame];
        if b.kind == Kind::Hole {
            let x = self.ship.pos.length() / b.radius;
            self.ship.pos -= self.ship.pos.normalize_or_zero() * hazard::infall(x) * b.radius * h;
        }
    }

    /// ชนผิวดาว หรือข้ามขอบฟ้าเหตุการณ์
    fn touch(&mut self) {
        for i in 0..self.sys.bodies.len() {
            let (b, o) = (self.sys.bodies[i], self.offsets[i]);
            let d = o.length();
            if b.kind == Kind::Shell && d > b.radius * 0.96 {
                self.ship.pos *= b.radius * 0.96 / d;
                continue;
            }
            if b.kind == Kind::Hole && d < b.radius * 1.03 {
                self.lose("ยานข้ามขอบฟ้าเหตุการณ์ ไม่มีสัญญาณใดกลับออกมาได้");
                return;
            }
            let floor = b.radius * b.bulk;
            if !b.solid() || d > floor {
                continue;
            }
            let up = o.normalize_or(DVec3::Y);
            let hit = -self.ship.vel.dot(up);
            if hit > 0.35 && !self.ship.cruise {
                self.lose("ยานชนผิวดาวด้วยความเร็วสูง");
                return;
            }
            self.ship.pos += up * (floor * 1.0002 - d);
            self.ship.vel += up * hit.max(0.0);
        }
    }

    fn change_frame(&mut self) {
        let now = self.ship.frame;
        let best = (0..self.sys.bodies.len())
            .filter(|&i| {
                let reach = self.sys.bodies[i].influence * if i == now { 1.1 } else { 1.0 };
                self.offsets[i].length() < reach
            })
            .min_by(|a, b| self.sys.bodies[*a].influence.total_cmp(&self.sys.bodies[*b].influence))
            .unwrap_or(0);
        if best == now {
            return;
        }
        if !self.ship.assist {
            self.ship.vel += self.sys.vel(now, self.jd) - self.sys.vel(best, self.jd);
        }
        self.ship.pos = self.offsets[best];
        self.ship.frame = best;
    }

    /// เร่งเวลาอยู่แล้วมีดาวดวงอื่นโคจรเข้ามาใกล้ ให้กลับเป็นเวลาปกติ
    fn guard_rate(&mut self) {
        if self.rate <= 1.0 {
            return;
        }
        let later = self.jd + self.rate * 1.5 / 86400.0;
        let me = self.sys.pos(self.ship.frame, later) + self.ship.pos;
        let close = (0..self.sys.bodies.len()).any(|i| {
            let b = &self.sys.bodies[i];
            let gap = |o: DVec3| o.length() < b.radius * b.bulk * 3.0;
            // ดาวแม่ของดวงที่จอดอยู่ด้วยไม่ได้เข้ามาใกล้ขึ้น
            let beside = i == self.ship.frame || self.sys.bodies[self.ship.frame].parent == Some(i);
            !beside && b.solid() && (gap(me - self.sys.pos(i, later)) || gap(self.offsets[i]))
        });
        if close {
            self.rate = 1.0;
            self.events.push(Event::Notice("มีดาวโคจรเข้ามาใกล้ กลับเป็นเวลาปกติแล้ว"));
        }
    }

    fn suffer(&mut self, h: f64) {
        let damage = hazard::assess(&self.sys, &self.offsets, self.site_t, &mut self.status, h);
        self.ahead += h * (1.0 / self.status.clock_rate.max(0.02) - 1.0);
        if !self.ship.assist && self.status.alarm == Alarm::None {
            let (i, clear) = self.clearance();
            let closing = -self.ship.vel.dot(self.offsets[i].normalize_or_zero()) * self.rate;
            if closing > 0.35 && clear / closing < 12.0 {
                self.status.alarm = Alarm::Collision;
            }
        }
        if damage > 0.0 {
            self.status.hull -= damage * h;
        } else if self.status.alarm == Alarm::None {
            self.status.hull = (self.status.hull + 2.5 * h).min(100.0);
        }
        if self.status.hull <= 0.0 {
            self.lose(match self.status.alarm {
                Alarm::Heat => "ตัวถังทนความร้อนไม่ไหว",
                Alarm::Radiation | Alarm::Beam => "รังสีทำลายระบบของยาน",
                Alarm::Shock => "คลื่นกระแทกฉีกยานออกเป็นชิ้น",
                Alarm::Gravity => "แรงไทดัลฉีกยานออกเป็นชิ้น",
                _ => "ยานเสียหายหนัก",
            });
        }
    }

    fn tick_scan(&mut self, h: f64) {
        let Some((i, k)) = self.scan else { return };
        if !self.in_scan_range(i) || self.dead.is_some() {
            self.scan = None;
            self.events.push(Event::Notice("สแกนไม่จบ หันหน้าเข้าหาเป้าและอยู่ในระยะ"));
            return;
        }
        let k = k + h / SCAN_TIME;
        if k < 1.0 {
            self.scan = Some((i, k));
            return;
        }
        self.scan = None;
        let seen = self.moment_sees(i);
        for p in [self.place_of(i), self.moment.filter(|_| seen)].into_iter().flatten() {
            let new = self.progress.find(p.slug);
            self.events.push(Event::Found { place: p, new });
        }
        if self.status.alarm == Alarm::None {
            self.keep_safe();
        }
    }

    pub(crate) fn push(&mut self, e: Event) {
        self.events.push(e);
    }
}

fn normal_top(clear: f64) -> f64 {
    (clear * 0.12).clamp(0.004, NORMAL_MAX)
}

/// แรงขับเมื่อปิดระบบช่วย (กม./วินาที²)
fn thrust(clear: f64) -> f64 {
    (clear * 0.002).clamp(0.002, 0.1)
}

/// ทุกสถานที่ในระบบเดียวกัน
pub fn places_in(system: &str) -> impl Iterator<Item = &'static Place> {
    PLACES.iter().filter(move |p| p.system == system)
}

/// มุมมองจากจุดจอดไปยังเป้า
pub fn look_at(dir: DVec3) -> DQuat {
    facing(dir)
}
