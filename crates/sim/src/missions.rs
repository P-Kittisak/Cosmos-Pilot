//! ภารกิจตามลำดับ ข้อความใน `{}` จะถูกแทนด้วยชื่อปุ่มตามอุปกรณ์ของผู้เล่น

use crate::ship::Controls;
use crate::world::{Event, World};

#[derive(Clone, Copy, Debug)]
pub enum Goal {
    /// หันยานรวมกี่เรเดียน
    Turn(f64),
    /// ดันคันเร่งถึงค่านี้
    Throttle(f64),
    /// ลดคันเร่งจนหยุด
    Halt,
    Scan(&'static str),
    /// อยู่ห่างจากวัตถุไม่เกินกี่เท่าของรัศมี
    Near(&'static str, f64),
    /// ปิดระบบช่วยบินแล้วลอยอยู่ครบกี่วินาที
    Float(f64),
    /// เวลาบนยานช้าลงเหลือไม่เกินค่านี้
    SlowClock(f64),
    /// รอดจากคลื่นกระแทก
    Survive,
}

pub struct Step {
    pub text: &'static str,
    pub goal: Goal,
}

pub struct Mission {
    pub title: &'static str,
    pub intro: &'static str,
    pub steps: &'static [Step],
}

const fn step(text: &'static str, goal: Goal) -> Step {
    Step { text, goal }
}

pub static MISSIONS: &[Mission] = &[
    Mission {
        title: "หัดบินเหนือโลก",
        intro: "คุณอยู่เหนือโลกราว 15,000 กม. ขนาดและระยะทั้งหมดในระบบสุริยะเป็นของจริง",
        steps: &[
            step("หันยานไปรอบๆ ด้วย{turn}", Goal::Turn(0.7)),
            step("เร่งเครื่องด้วย{throttle}", Goal::Throttle(0.5)),
            step("ลดคันเร่งกลับมาที่ศูนย์ด้วย{stop} ยานจะค่อยๆ หยุด", Goal::Halt),
            step("กด {scan} เพื่อสแกนโลก ถ้าโลกหลุดจากกลางจอ กด {go} ให้ยานหันกลับไปเอง", Goal::Scan("earth")),
        ],
    },
    Mission {
        title: "ไปดวงจันทร์",
        intro: "ยานอะพอลโลใช้เวลาราวสามวัน โหมดเร่งของเราเป็นเรื่องสมมติ จึงถึงในไม่ถึงนาที",
        steps: &[
            step("เปิด {map} เลือก ดวงจันทร์ แล้วสั่งบินไป", Goal::Near("moon", 6.0)),
            step("กด {scan} เพื่อสแกนดวงจันทร์", Goal::Scan("moon")),
            step("ปิดระบบช่วยบินด้วย{assist} แล้วปล่อยลอย 8 วินาที แรงโน้มถ่วงจริงจะดึงยานเร็วขึ้นทีละนิด", Goal::Float(8.0)),
        ],
    },
    Mission {
        title: "ดาวเคราะห์แดง",
        intro: "ดาวอังคารอยู่ตรงตำแหน่งจริงของวันนี้ ระยะทางจึงเปลี่ยนไปทุกวัน",
        steps: &[
            step("บินไปดาวอังคารแล้วสแกน", Goal::Scan("mars")),
            step("สแกนโฟบอส ดวงจันทร์ที่กำลังตกลงหาดาวอังคารช้าๆ", Goal::Scan("phobos")),
        ],
    },
    Mission {
        title: "แถบรังสีของดาวพฤหัสบดี",
        intro: "ใกล้ดาวพฤหัสบดีมีรังสีแรงจนทำให้ยานเสียหายได้ ดูมาตรวัดรังสีไว้",
        steps: &[
            step("สแกนดาวพฤหัสบดี", Goal::Scan("jupiter")),
            step("เข้าไปสแกนไอโอในแถบรังสี แล้วรีบออกมา", Goal::Scan("io")),
            step("สแกนยูโรปา ดวงจันทร์ที่มีมหาสมุทรใต้น้ำแข็ง", Goal::Scan("europa")),
        ],
    },
    Mission {
        title: "วงแหวนดาวเสาร์",
        intro: "วงแหวนกว้างกว่าสองแสนกิโลเมตร แต่หนาเพียงหลักสิบเมตร",
        steps: &[
            step("สแกนดาวเสาร์", Goal::Scan("saturn")),
            step("สแกนเอนเซลาดัส แล้วมองหาพวยน้ำแข็งที่ขั้วใต้", Goal::Scan("enceladus")),
        ],
    },
    Mission {
        title: "เฉียดดวงอาทิตย์",
        intro: "เกราะของเราทนได้ราว 1,650 เคลวิน เท่ากับยานพาร์กเกอร์ของนาซา",
        steps: &[
            step("สแกนดวงอาทิตย์จากจุดจอด", Goal::Scan("sun")),
            step("บังคับเองเข้าใกล้กว่า 9 เท่าของรัศมีดวงอาทิตย์ อย่าให้ร้อนเกินขีดแดง", Goal::Near("sun", 9.0)),
        ],
    },
    Mission {
        title: "เงาของดวงจันทร์",
        intro: "ข้ามเวลาไปวันที่ 2 สิงหาคม 2027 ดูเงาดวงจันทร์ทอดลงบนโลก",
        steps: &[step("เปิด {map} เลือก สุริยุปราคาเต็มดวง แล้วสแกนโลกเมื่อไปถึง", Goal::Scan("solar-eclipse"))],
    },
    Mission {
        title: "ออกนอกระบบสุริยะ",
        intro: "ดาวดวงอื่นไกลเกินกว่าจะบินไปถึงได้ในชั่วชีวิต จากตรงนี้เราต้องใช้วาร์ปซึ่งเป็นเรื่องสมมติ",
        steps: &[
            step("สแกนยานวอยเอเจอร์ 1 ของที่มนุษย์สร้างซึ่งอยู่ไกลที่สุด", Goal::Scan("voyager-1")),
            step("วาร์ปไประบบ TRAPPIST-1 แล้วสแกน TRAPPIST-1e", Goal::Scan("trappist-1e")),
        ],
    },
    Mission {
        title: "ชีวิตของดาว",
        intro: "ดาวเกิดจากเมฆก๊าซ และคืนก๊าซกลับสู่อวกาศเมื่อตาย",
        steps: &[
            step("สแกนเนบิวลานายพราน แหล่งเกิดดาว", Goal::Scan("star-formation")),
            step("สแกนเนบิวลาเฮลิกซ์ ดาวที่กำลังจากไป", Goal::Scan("planetary-nebula")),
            step("สแกนพัลซาร์ดวงแรก ระวังลำรังสีที่กวาดผ่าน", Goal::Scan("pulsar")),
        ],
    },
    Mission {
        title: "หนีซูเปอร์โนวา",
        intro: "ดาวยักษ์ดวงนี้จะระเบิดหลังเราไปถึงไม่นาน เตรียมหันหนีไว้ให้ดี",
        steps: &[
            step("สแกนดาวยักษ์ก่อนระเบิดให้ทัน", Goal::Scan("supernova-cc")),
            step("เมื่อดาวระเบิด หันหนีแล้วเร่งเต็มที่ รอดให้ได้ 12 วินาที", Goal::Survive),
        ],
    },
    Mission {
        title: "ปากเหวหลุมดำ",
        intro: "หลุมดำใจกลางทางช้างเผือกหนักราวสี่ล้านเท่าของดวงอาทิตย์",
        steps: &[
            step("สแกนหลุมดำคนยิงธนู A*", Goal::Scan("black-hole")),
            step("เข้าใกล้จนเวลาบนยานเหลือ 85% ของเวลาบนโลก ต่ำกว่า 3 เท่าของรัศมีขอบฟ้าจะเริ่มหนียาก", Goal::SlowClock(0.85)),
        ],
    },
    Mission {
        title: "ออกจากบ้าน",
        intro: "มองทางช้างเผือกจากด้านนอก แล้วไปหาเพื่อนบ้าน",
        steps: &[
            step("สแกนทางช้างเผือกจากด้านนอก", Goal::Scan("milky-way")),
            step("สแกนกาแล็กซีแอนโดรเมดา", Goal::Scan("andromeda")),
            step("สแกนใยเอกภพ โครงสร้างใหญ่ที่สุดที่เรารู้จัก", Goal::Scan("cosmic-web")),
        ],
    },
    Mission {
        title: "แสงแรก",
        intro: "แสงที่เก่าที่สุดเท่าที่มองเห็นได้ เดินทางมา 13,800 ล้านปี",
        steps: &[step("สแกนแสงแรกของเอกภพ", Goal::Scan("cmb"))],
    },
];

/// ตัวนับของขั้นที่กำลังทำ
#[derive(Clone, Copy, Debug, Default)]
pub struct Tracker {
    acc: f64,
    for_step: (usize, usize),
}

impl World {
    pub(crate) fn tick_missions(&mut self, _c: &Controls, h: f64) {
        let key = (self.progress.mission, self.progress.step);
        let Some(goal) = MISSIONS.get(key.0).and_then(|m| m.steps.get(key.1)).map(|s| s.goal) else { return };
        if self.tracker.for_step != key {
            self.tracker = Tracker { acc: 0.0, for_step: key };
        }
        let near = |slug: &str, k: f64| {
            self.sys.find(slug).is_some_and(|i| self.offset(i).length() < k * self.sys.bodies[i].radius)
        };
        let done = match goal {
            Goal::Turn(a) => {
                if self.pilot.is_none() {
                    self.tracker.acc += self.ship.spin.truncate().length() * h;
                }
                self.tracker.acc >= a
            }
            Goal::Throttle(k) => self.ship.throttle >= k,
            Goal::Halt => self.ship.throttle.abs() < 0.03,
            Goal::Scan(slug) => self.progress.has(slug),
            Goal::Near(slug, k) => near(slug, k) && self.pilot.is_none(),
            Goal::Float(s) => {
                if !self.ship.assist {
                    self.tracker.acc += h;
                }
                self.tracker.acc >= s
            }
            Goal::SlowClock(k) => self.status.clock_rate <= k,
            Goal::Survive => {
                if crate::hazard::blast(self.at, self.site_t).is_some() {
                    self.tracker.acc += h;
                } else {
                    self.tracker.acc = 0.0;
                }
                self.tracker.acc >= 12.0
            }
        };
        if !done {
            return;
        }
        if key.1 + 1 < MISSIONS[key.0].steps.len() {
            self.progress.step += 1;
            self.push(Event::StepDone);
        } else {
            self.progress.mission += 1;
            self.progress.step = 0;
            self.push(Event::MissionDone(key.0));
        }
    }
}
