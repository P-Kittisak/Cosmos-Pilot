//! ยานและการควบคุม

use glam::{DQuat, DVec3, dvec3};

/// ค่าจากแป้นพิมพ์ เมาส์ หรือนิ้ว ทุกค่าอยู่ในช่วง -1 ถึง 1
#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    /// บวกคือเงยหน้า
    pub pitch: f64,
    /// บวกคือหันขวา
    pub yaw: f64,
    /// บวกคือเอียงขวา
    pub roll: f64,
    /// ความเร็วที่คันเร่งเลื่อน ต่อวินาที
    pub throttle: f64,
    pub boost: bool,
}

impl Controls {
    pub fn steering(&self) -> f64 {
        self.pitch.abs().max(self.yaw.abs())
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Ship {
    /// วัตถุที่ยานเคลื่อนไปด้วยกัน
    pub frame: usize,
    /// ตำแหน่งเทียบกับ `frame` (กม.)
    pub pos: DVec3,
    /// ความเร็วเทียบกับ `frame` (กม./วินาที)
    pub vel: DVec3,
    pub att: DQuat,
    /// ความเร็วการหมุนรอบแกน x, y, z ของยาน (เรเดียน/วินาที)
    pub spin: DVec3,
    /// −0.25 ถึง 1
    pub throttle: f64,
    /// ระบบช่วยบิน
    pub assist: bool,
    /// โหมดเร่ง
    pub cruise: bool,
}

impl Ship {
    pub fn fwd(&self) -> DVec3 {
        self.att * DVec3::NEG_Z
    }
    pub fn up(&self) -> DVec3 {
        self.att * DVec3::Y
    }

    /// หันไปทิศ `dir` ทันที
    pub fn face(&mut self, dir: DVec3) {
        self.att = facing(dir);
        self.spin = DVec3::ZERO;
    }

    /// มุมคลาดจากทิศ `dir` (เรเดียน)
    pub fn off(&self, dir: DVec3) -> f64 {
        self.fwd().angle_between(dir)
    }

    pub fn turn(&mut self, c: &Controls, dt: f64) {
        let want = dvec3(c.pitch * 0.85, -c.yaw * 0.85, -c.roll * 1.5);
        self.spin += (want - self.spin) * (1.0 - (-dt / 0.18).exp());
        self.att = (self.att * DQuat::from_scaled_axis(self.spin * dt)).normalize();
    }

    /// คำสั่งที่จะหันไปทิศ `dir` และตั้งยานให้ตรงกับระนาบสุริยวิถี
    pub fn steer_to(&self, dir: DVec3) -> Controls {
        let d = self.att.inverse() * dir;
        let u = self.att.inverse() * DVec3::Y;
        let k = |e: f64| (e * 2.4).clamp(-1.0, 1.0);
        Controls {
            pitch: k(d.y.atan2(d.x.hypot(d.z))),
            yaw: k(d.x.atan2(-d.z)),
            // มองตรงขึ้นหรือลงแล้วไม่มีแนวระดับให้เทียบ
            roll: if u.x.hypot(u.y) > 0.3 { k(u.x.atan2(u.y) * 0.5) } else { 0.0 },
            ..Controls::default()
        }
    }
}

pub fn facing(dir: DVec3) -> DQuat {
    let z = -dir.normalize_or(DVec3::NEG_Z);
    let x = DVec3::Y.cross(z).normalize_or(DVec3::X);
    DQuat::from_mat3(&glam::DMat3::from_cols(x, z.cross(x), z))
}
