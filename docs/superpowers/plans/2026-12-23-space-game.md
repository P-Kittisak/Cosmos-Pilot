# เกมท่องอวกาศ Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: superpowers:executing-plans ทำทีละ task

**Goal:** เกมขับยานสำรวจบนเว็บ ภาพและขนาดจริง ขับง่าย ครอบคลุมทั้ง 140 หัวข้อของ Project_4

**Architecture:** `sim` เป็นตรรกะล้วน (f64, กม., ไม่รู้จักเบราว์เซอร์ ทดสอบบนเครื่องได้) `scenes` แปลงสถานที่เป็น `Frame` `game` วาดทีละชั้นจากไกลมาใกล้ แต่ละชั้นใช้หน่วยและ near/far ของตัวเอง จึงไม่สั่นแม้ระยะจริง

**Tech Stack:** Rust edition 2024, Leptos 0.8 CSR, glow (WebGL2), glam, Trunk ใช้ crate ชุดเดียวกับ Project_4 build แบบ `--offline`

**Spec:** [2026-12-23-space-game-design.md](../specs/2026-12-23-space-game-design.md)

## Global Constraints
- ไม่แก้ไฟล์ของ Project_4 ใช้เครื่องมือใน `.tools` ของ Project_4 ได้ ถ้า Project_7 ไม่มีของตัวเอง
- เปิดเล่นด้วย `start.cmd` ไฟล์เดียว พอร์ต 4187 ไม่ต้องต่อเน็ต
- ข้อความทั้งหมดเป็นภาษาไทย สิ่งสมมติ (วาร์ป โหมดเร่ง เกราะ) ต้องบอกว่า "สมมติ"
- พิกัด: ระนาบ xz คือสุริยวิถี J2000, `ecl(x,y,z) = (x, z, -y)` หน่วย กม. และ กม./วินาที

## Review Focus
1. สลับแท็บหรือเครื่องค้างแล้วเฟรมถัดไป dt ยาวหลายวินาที: ยานต้องไม่ทะลุดาว
2. บันทึกในเบราว์เซอร์เสียหรือมาจากรุ่นเก่า: ต้องเริ่มเกมได้ ไม่จอดำ
3. เส้นทางบินอัตโนมัติมีดวงอาทิตย์หรือดาวอื่นขวาง: ต้องอ้อม
4. เร่งเวลาขณะอยู่ใกล้ดวงจันทร์ที่กำลังโคจรเข้าหา: ต้องไม่ถูกชนโดยไม่รู้ตัว
5. กดวาร์ปซ้ำ หรือเปลี่ยนเป้าระหว่างวาร์ป หรือยานพังระหว่างวาร์ป: ต้องไปจบที่เดียวและควบคุมได้

ทั้ง 5 ข้อมีเทสต์ใน task 3, 4, 5 และ 7

---

### Task 1: โครงโปรเจค
**Files:** `Cargo.toml`, `crates/content` และ `crates/scenes` (คัดลอก), `crates/server/src/{lib,main}.rs`, `scripts/{env,build,check}.ps1`, `start.cmd`, `.gitignore`
- [ ] คัดลอก content, scenes พร้อมเทสต์, assets, `serve.rs`
- [ ] `tg-server <dist> [port]` เปิดเบราว์เซอร์ผ่าน start.cmd
- [ ] `cargo test --offline` ของสองส่วนที่คัดลอกผ่าน

### Task 2: ดาวในตำแหน่งจริง
**Files:** `scripts/make-orbits.mjs`, `crates/sim/data/orbits.txt`, `crates/sim/src/{orbit,bodies,moon}.rs`, `crates/sim/tests/ephemeris.rs`
**Produces:** `System { bodies: Vec<Body> }`, `System::solar()`, `find(&str) -> Option<usize>`, `pos(i, jd) -> DVec3`, `vel(i, jd) -> DVec3`, `rotation(i, jd) -> DQuat`, `Body { slug, name, radius, gm, parent, kind, influence, .. }`
- [ ] ดึงองค์ประกอบวงโคจรของดวงจันทร์และวัตถุเล็กจาก JPL Horizons ณ 2026-12-23
- [ ] เทสต์: ทุกหัวข้อที่ฉากเป็น `body:`/`comet:` มีใน `solar()`; โลกห่างดวงอาทิตย์ 0.983–1.017 au; ดวงจันทร์ห่างโลก 356,000–407,000 กม.; 2027-08-02 10:07 UT แกนเงาดวงจันทร์ผ่านห่างศูนย์กลางโลกไม่เกิน 2,500 กม.; 2028-12-31 16:52 UT ดวงจันทร์อยู่ในเงามืดโลก; เที่ยงวันที่กรีนิชหันเข้าหาดวงอาทิตย์; รัศมีตรงกับเนื้อหาใน 3%

### Task 3: การบิน
**Files:** `crates/sim/src/{ship,world}.rs`, `crates/sim/tests/flight.rs`
**Produces:** `World::new()`, `World::step(dt: f64, &Controls)`, `Controls { pitch, yaw, roll, throttle, boost }`, `Ship { frame, pos, vel, att, throttle, assist, cruise, .. }`, `World::clearance() -> (usize, f64)`, `World::take_events() -> Vec<Event>`
- [ ] โหมดปกติ: ระบบช่วยไล่ความเร็วตามคันเร่ง (เวลาตอบสนอง 1.2 วิ) ปิดแล้วเป็นแรงเฉื่อยกับแรงโน้มถ่วงจริง
- [ ] โหมดเร่ง: ความเร็ว = คันเร่ง × 0.4/วิ × ระยะห่างจากผิวดาวที่ใกล้ที่สุด
- [ ] เทสต์: ปล่อยคันเร่งแล้วหยุด; ปิดระบบช่วยแล้วไหลต่อ; ความเร็ววงกลมที่ 400 กม. เหนือโลกโคจรครบรอบโดยรัศมีเพี้ยนไม่เกิน 1%; dt 5 วินาทีไม่ทะลุโลก; เปลี่ยนกรอบอ้างอิงแล้วตำแหน่งไม่กระโดด; เร่งเวลาแล้วลดเหลือ 1 เท่าเองเมื่อมีดาวเข้าใกล้

### Task 4: บินอัตโนมัติ วาร์ป และข้ามเวลา
**Files:** `crates/sim/src/{pilot,places}.rs`, `crates/sim/tests/travel.rs`
**Produces:** `Place { slug, kind, .. }`, `places() -> &'static [Place]`, `World::go(slug) -> Result<(), &'static str>`, `World::target`
- [ ] เป้าในระบบเดียวกันบินด้วยโหมดเร่ง เป้านอกระบบใช้วาร์ป (ชาร์จ 2.5 วิ อุโมงค์ 3.5 วิ) เหตุการณ์ข้ามเวลาไปวันจริง
- [ ] เทสต์: โลกถึงดาวเสาร์ 40–80 วินาที และหันหน้าเข้าหาดาว; ไปถึงได้ทุกที่ใน `places()`; ดวงอาทิตย์ขวางแล้วอ้อม; สั่งวาร์ปซ้ำแล้วจบที่เป้าล่าสุดที่เดียว

### Task 5: อันตราย
**Files:** `crates/sim/src/hazard.rs`, `crates/sim/tests/hazard.rs`
**Produces:** `Status { hull, temp_k, dose, clock_rate, alarm }`
- [ ] ความร้อน T = T★·√(R/2r) เกราะทนถึง 1,650 K; รังสีดาวพฤหัสบดีตามค่าที่วงโคจรของดวงจันทร์สี่ดวง; ลำแสงพัลซาร์; เวลาช้าลง √(1−rs/r); ใกล้หลุมดำแรงขับลดลงจนหนีไม่ได้
- [ ] เทสต์: ที่ 0.05 au ปลอดภัย ที่ 3 R☉ เสียหาย; ที่ 2 rs อัตราเวลา 0.707; ข้ามขอบฟ้าแล้วกลับจุดปลอดภัยพร้อมตัวถัง 100; พังระหว่างวาร์ปแล้วยังควบคุมได้

### Task 6: สแกน สมุดบันทึก ภารกิจ บันทึกเกม
**Files:** `crates/sim/src/{progress,missions}.rs`, `crates/sim/tests/progress.rs`
**Produces:** `Progress { found, mission, step, .. }`, `Progress::save() -> String`, `Progress::load(&str) -> Self`, `unlocks(slug) -> Vec<&'static str>`, `MISSIONS`
- [ ] เทสต์: ทุกหัวข้อใน 140 ปลดล็อกได้จากสถานที่อย่างน้อยหนึ่งแห่ง; เล่นภารกิจจนจบด้วยการบินอัตโนมัติได้; บันทึกแล้วโหลดได้ค่าเดิม; ข้อความเสียให้ค่าเริ่มต้น

### Task 7: ภาพของสถานที่
**Files:** `crates/scenes/src/{real,site,craft}.rs`, แก้ `frame.rs` เพิ่ม `Fog` และเงาอุปราคา, `crates/scenes/tests/game.rs`
**Produces:** `real::body(slug, rot, sun, t) -> Frame`, `site::frame(slug, t, eye) -> Frame`, `craft::{ship, cockpit}() -> Frame`
- [ ] เทสต์: ทุกสถานที่ให้ Frame ที่ไม่ว่างและไม่มี NaN

### Task 8: ตัววาดแบบเป็นชั้นและตัวเกม
**Files:** `crates/game/src/gl/{mod,shaders}.rs`, `crates/game/src/{main,engine,input,hud,audio}.rs`
- [ ] `Renderer::sky`, `Renderer::layer(&Frame, &View)`, หมอกเรย์มาร์ชด้วย noise 3 มิติ, อุโมงค์วาร์ป
- [ ] เมาส์ลาก/แป้นพิมพ์/สัมผัส มุมมองในและนอกยาน เสียงเครื่องยนต์กับสัญญาณเตือน ลดความละเอียดเองเมื่อเครื่องช้า

### Task 9: หน้าจอ
**Files:** `crates/game/src/ui/{title,map,logbook,panels}.rs`, `style.css`, `index.html`
- [ ] หน้าเริ่ม แผนที่จุดหมาย สมุดบันทึกพร้อมแหล่งอ้างอิง ภารกิจ ตั้งค่า วิธีเล่น แผงเวลา ปุ่มสัมผัส

### Task 10: ตรวจในเบราว์เซอร์จริงและ README
- [ ] เล่นภารกิจแรกด้วยแป้นพิมพ์จริง ไปทุกสถานที่แล้วไม่มี error ใน console ตรวจจอมือถือ วัดเฟรมเรต
- [ ] `scripts/check.ps1` ผ่านทั้งหมด เขียน README
