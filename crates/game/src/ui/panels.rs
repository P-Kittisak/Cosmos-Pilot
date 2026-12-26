//! แผงเวลา ตั้งค่า และวิธีเล่น

use super::icon::Icon;
use super::{can_fill, state};
use crate::engine;
use leptos::prelude::*;
use tg_sim::missions::MISSIONS;
use tg_sim::text;
use tg_sim::world::RATES;

#[component]
pub fn Time() -> impl IntoView {
    let s = state();
    let h = s.hud;
    let set = move |r: f64| {
        engine::with(|g| g.world.set_rate(r));
    };
    let jump = move |e| {
        let ms = js_sys::Date::parse(&event_target_value(&e));
        // ช่วงที่สูตรวงโคจรยังแม่นพอ
        let jd = ms / 86_400_000.0 + 2_440_588.0;
        if ms.is_finite() && (2_415_020.0..2_488_070.0).contains(&jd) {
            engine::with(|g| g.world.set_date(jd));
        } else if ms.is_finite() {
            s.tell("เลือกได้ระหว่าง ค.ศ. 1900 ถึง 2099 นอกช่วงนี้ตำแหน่งดาวไม่แม่นพอ".into());
        }
    };
    view! {
        <div class="pop" role="dialog" aria-label="เวลา">
            <button type="button" class="close" aria-label="ปิดแผงเวลา" on:click=move |_| s.panel.set(None)><Icon name="end" /></button>
            <h2>"เร่งเวลา"</h2>
            <div class="tabs">
                {RATES
                    .into_iter()
                    .map(|r| {
                        view! {
                            <button type="button" aria-pressed=move || h.with(|h| h.rate == r).to_string() on:click=move |_| set(r)>
                                {format!("×{}", text::commas(r))}
                            </button>
                        }
                    })
                    .collect_view()}
            </div>
            <p>"ดูดาวหมุนและดวงจันทร์โคจรได้เร็วขึ้น ยานจอดนิ่งข้างดาวดวงเดิม ถ้าปิดช่วยบินไว้จะเร่งได้ถึง ×1,000"</p>
            <label>"ข้ามไปวันที่ "<input type="date" min="1900-01-01" max="2099-12-31" on:change=jump /></label>
            <button type="button" class="link" on:click=move |_| { engine::with(|g| { g.world.set_date(g.world.today) }); }>"กลับมาวันนี้"</button>
        </div>
    }
}

#[component]
pub fn Settings() -> impl IntoView {
    let s = state();
    let o = s.options;
    let sure = RwSignal::new(false);
    // จอแต่ละแบบเลือกได้ไม่เท่ากัน
    let (speeds, now) = engine::with(|g| (g.pace.choices(), g.pace.every())).unwrap_or_default();
    view! {
        <div class="sheet small" role="dialog" aria-label="ตั้งค่า">
            <header>
                <h2>"ตั้งค่า"</h2>
                <button type="button" class="close" aria-label="ปิดตั้งค่า" on:click=move |_| s.panel.set(None)><Icon name="end" /></button>
            </header>
            <div class="body fields">
                <label>
                    <span>"เสียง"</span>
                    <input type="range" min="0" max="100" prop:value=move || (o.get().volume * 100.0).to_string()
                        on:input=move |e| o.update(|o| o.volume = event_target_value(&e).parse::<f32>().unwrap_or(60.0) / 100.0) />
                </label>
                <label>
                    <span>"ความไวการหันยาน"</span>
                    <input type="range" min="40" max="200" prop:value=move || (o.get().sense * 100.0).to_string()
                        on:input=move |e| o.update(|o| o.sense = event_target_value(&e).parse::<f64>().unwrap_or(100.0) / 100.0) />
                </label>
                <label>
                    <span>"ความละเอียดภาพ"</span>
                    <select on:change=move |e| o.update(|o| o.quality = event_target_value(&e).parse().unwrap_or(0))>
                        <option value="0" selected=move || o.get().quality == 0>"ปรับให้ลื่นเสมอ"</option>
                        <option value="1" selected=move || o.get().quality == 1>"ประหยัด"</option>
                        <option value="2" selected=move || o.get().quality == 2>"คมชัด"</option>
                        <option value="3" selected=move || o.get().quality == 3>"สูงสุด (การ์ดจอแรง)"</option>
                    </select>
                </label>
                <label>
                    <span>"อัตราภาพ"</span>
                    <select on:change=move |e| o.update(|o| o.every = event_target_value(&e).parse().unwrap_or(1))>
                        {speeds
                            .into_iter()
                            .map(|(n, fps)| {
                                let name = if n == 1 { format!("ตามจอ {fps} FPS") } else { format!("{fps} FPS ประหยัดไฟ") };
                                view! { <option value=n.to_string() selected=now == n>{name}</option> }
                            })
                            .collect_view()}
                    </select>
                </label>
                <label class="tick">
                    <input type="checkbox" prop:checked=move || o.get().fps on:change=move |e| o.update(|o| o.fps = event_target_checked(&e)) />
                    <span>"แสดงอัตราภาพ (FPS)"</span>
                </label>
                <label class="tick">
                    <input type="checkbox" prop:checked=move || o.get().invert on:change=move |e| o.update(|o| o.invert = event_target_checked(&e)) />
                    <span>"กลับทิศเงยก้มแบบคันบังคับเครื่องบิน"</span>
                </label>
                <label class="tick">
                    <input type="checkbox" prop:checked=move || o.get().tags on:change=move |e| o.update(|o| o.tags = event_target_checked(&e)) />
                    <span>"แสดงชื่อดาวบนจอ"</span>
                </label>
                <label class="tick">
                    <input type="checkbox" prop:checked=move || s.missions.get() on:change=move |e| s.missions.set(event_target_checked(&e))
                        disabled=move || s.progress.with(|p| p.mission >= MISSIONS.len()) />
                    <span>"แสดงภารกิจ"</span>
                </label>
                <div class="wipe">
                    <button type="button" on:click=move |_| s.film.set(true)>"ดูคลิปแนะนำเกม"</button>
                    <button type="button" on:click=move |_| {
                        if sure.get() {
                            engine::with(|g| g.restart());
                            s.refresh();
                            s.card.set(None);
                            s.topic.set(None);
                            s.panel.set(None);
                        } else {
                            sure.set(true);
                        }
                    }>
                        {move || if sure.get() { "กดอีกครั้งเพื่อลบสมุดบันทึกและภารกิจทั้งหมด" } else { "เริ่มใหม่ตั้งแต่ต้น" }}
                    </button>
                </div>
            </div>
        </div>
    }
}

const KEYS: &[(&str, &str)] = &[
    ("ลากเมาส์ / ลูกศร", "หันยาน"),
    ("A D", "หันซ้าย ขวา"),
    ("Q E", "เอียงซ้าย ขวา"),
    ("ล้อเมาส์ / W S", "เพิ่ม ลดคันเร่ง"),
    ("Shift", "เร่งพิเศษขณะกดค้าง"),
    ("X", "หยุด"),
    ("Space", "สแกน"),
    ("R", "เปลี่ยนเป้าไปดวงใกล้ๆ"),
    ("F", "ให้ยานบินไปหาเป้าเอง กดซ้ำเพื่อยกเลิก"),
    ("C", "เปิด ปิดโหมดเร่ง"),
    ("Z", "เปิด ปิดระบบช่วยบิน"),
    ("V", "สลับในห้องนักบินกับนอกยาน"),
    ("ลากปุ่มขวา", "หมุนกล้องนอกยาน"),
    ("M L T", "แผนที่ สมุดบันทึก เวลา"),
    ("G", "โรงเก็บยาน เปลี่ยนสกินที่ได้จากภารกิจ"),
    ("N", "ปิด เปิดเสียง"),
    ("P", "แสดงอัตราภาพ (FPS)"),
];
const TOUCH: &[(&str, &str)] = &[
    ("ลากนิ้วบนจอ", "หันยาน ยิ่งลากไกลยิ่งหันเร็ว"),
    ("แถบคันเร่ง", "เพิ่ม ลดความเร็ว ขีดในแถบคือศูนย์ ต่ำกว่านั้นคือถอยหลัง"),
    ("แตะชื่อดาว", "เลือกเป็นเป้า"),
    ("ปุ่ม ไปหาเป้า", "ให้ยานบินไปเอง แตะซ้ำเพื่อยกเลิก"),
    ("กดค้าง เร่งพิเศษ", "เร็วขึ้นขณะกด"),
    ("ปุ่ม สแกน", "เก็บข้อมูลดาวที่อยู่ตรงหน้า"),
    ("ปุ่ม ช่วยบิน", "ปิดแล้วยานลอยตามแรงโน้มถ่วงจริง"),
    ("ลากสองนิ้ว", "หมุนกล้องนอกยาน"),
    ("เมนู โรงเก็บยาน", "เปลี่ยนสกินที่ได้จากภารกิจ"),
];

#[component]
pub fn Help() -> impl IntoView {
    let s = state();
    let keys = if s.touch { TOUCH } else { KEYS };
    view! {
        <div class="sheet help" role="dialog" aria-label="วิธีเล่น">
            <header>
                <h2>"วิธีเล่น"</h2>
                <button type="button" class="close" aria-label="ปิดวิธีเล่น" on:click=move |_| s.panel.set(None)><Icon name="end" /></button>
            </header>
            <div class="body text" tabindex="0" role="region" aria-label="เนื้อหาวิธีเล่น">
                <p>"วิธีที่ง่ายที่สุด: เปิดแผนที่ เลือกที่หมาย ยานจะบินไปจอดให้เอง แล้วสแกนเพื่อเก็บเรื่องลงสมุดบันทึก"</p>
                <dl class="keys">
                    {keys.iter().map(|(k, v)| view! { <div><dt>{*k}</dt><dd>{*v}</dd></div> }).collect_view()}
                </dl>
                {(s.touch && !can_fill()).then(|| view! {
                    <p>"เล่นเต็มจอบน iPhone: แตะปุ่มแชร์ของ Safari แล้วเลือก เพิ่มไปยังหน้าจอโฮม จากนั้นเปิดเกมจากไอคอน"</p>
                })}
                <h2>"ของจริง"</h2>
                <ul>
                    <li>"ขนาด ระยะ และการหมุนของดาวในระบบสุริยะ ตำแหน่งดาวเคราะห์คำนวณจากค่าของ JPL ตามวันที่ในเกม"</li>
                    <li>"ผิวดาวจากภาพถ่ายของยานสำรวจ ดวงที่ยังไม่มีแผนที่ใช้ผิวจำลอง"</li>
                    <li>"ดาวบนฟ้าเป็นดาวจริงจากแคตตาล็อก Hipparcos"</li>
                    <li>"แรงโน้มถ่วงเมื่อปิดช่วยบิน ความร้อนตามระยะจากดาวฤกษ์ รังสีรอบดาวพฤหัสบดี และเวลาที่ช้าลงใกล้หลุมดำ"</li>
                </ul>
                <h2>"เรื่องสมมติ"</h2>
                <ul>
                    <li>"โหมดเร่งและวาร์ป ไม่มีสิ่งใดที่เรารู้จักเดินทางเร็วกว่าแสงได้ ของจริงวอยเอเจอร์ 1 ใช้เวลาเกือบ 50 ปีกว่าจะไปถึงจุดที่อยู่ตอนนี้"</li>
                    <li>"ยานลำนี้และเครื่องยนต์ที่หนีแรงดึงของหลุมดำได้"</li>
                    <li>"ซูเปอร์โนวาและดาวชนกันย่อเวลาให้ดูจบในไม่กี่วินาที"</li>
                    <li>"สีและความสว่างของเนบิวลาเร่งแบบภาพถ่าย ตาเปล่าจะเห็นจางกว่านี้มาก"</li>
                    <li>"เส้นละอองที่วิ่งผ่านยานมีไว้ให้รู้สึกถึงความเร็ว"</li>
                </ul>
                <h2>"ที่มา"</h2>
                <p>"เนื้อหาและแหล่งอ้างอิงจากเว็บท่องเอกภพ ภาพผิวดาวจาก Solar System Scope (CC BY 4.0) และ NASA/JPL/USGS วงโคจรจาก JPL Horizons ดาวจาก Hipparcos (ESA) ทางช้างเผือกจากข้อมูล Gaia (ESA)"</p>
                <p>"เสียงที่ได้ยินคือเสียงในห้องนักบิน อวกาศข้างนอกเงียบสนิท"</p>
            </div>
        </div>
    }
}
