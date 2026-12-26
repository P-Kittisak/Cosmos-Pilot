//! ตัววาด WebGL2 วาดท้องฟ้าก่อน แล้ววาดทีละชั้นจากไกลมาใกล้
//!
//! แต่ละชั้นมีหน่วยและช่วงความลึกของตัวเอง ระยะจริงของระบบสุริยะจึงไม่ทำให้ภาพสั่น

mod noise;
mod shaders;

use glam::{Mat3, Mat4, Quat, Vec2, Vec3, vec2};
use glow::HasContext;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use te_scenes::cloud::CloudKind;
use te_scenes::frame::{FogKind, Frame, Mat, Rgb, RingKind, Sphere, Vertex};
use te_scenes::ship::{self, Look};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, ImageBitmap, WebGl2RenderingContext};

type Gl = Rc<glow::Context>;

struct Program {
    id: glow::Program,
    parts: [glow::Shader; 2],
    at: RefCell<HashMap<&'static str, Option<glow::UniformLocation>>>,
}

struct Texture {
    id: glow::Texture,
    ready: Rc<Cell<bool>>,
}

/// ผืนผ้าใบครึ่งความละเอียดสำหรับก๊าซ ซึ่งนุ่มอยู่แล้วแต่วาดหนักที่สุดในเกม
#[derive(Clone, Copy)]
struct Half {
    frame: glow::Framebuffer,
    tex: glow::Texture,
    size: (i32, i32),
}

#[derive(Clone, Copy)]
struct Mesh {
    vao: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
}

/// มุมมองของกล้องสำหรับหนึ่งชั้น
#[derive(Clone, Copy)]
pub struct View {
    pub eye: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub fwd: Vec3,
    /// แทนเจนต์ของครึ่งมุมมองแนวนอนและแนวตั้ง
    pub tan: Vec2,
    pub vp: Mat4,
}

impl View {
    pub fn new(eye: Vec3, rot: Quat, tan: Vec2, near: f32, far: f32) -> Self {
        let (right, up, fwd) = (rot * Vec3::X, rot * Vec3::Y, rot * -Vec3::Z);
        let view = Mat4::from_cols(
            glam::vec4(right.x, up.x, -fwd.x, 0.0),
            glam::vec4(right.y, up.y, -fwd.y, 0.0),
            glam::vec4(right.z, up.z, -fwd.z, 0.0),
            glam::vec4(-right.dot(eye), -up.dot(eye), fwd.dot(eye), 1.0),
        );
        let proj = Mat4::from_cols(
            glam::vec4(1.0 / tan.x, 0.0, 0.0, 0.0),
            glam::vec4(0.0, 1.0 / tan.y, 0.0, 0.0),
            glam::vec4(0.0, 0.0, (far + near) / (near - far), -1.0),
            glam::vec4(0.0, 0.0, 2.0 * far * near / (near - far), 0.0),
        );
        Self { eye, right, up, fwd, tan, vp: proj * view }
    }
}

/// ฉากหลังของเฟรม
pub struct Sky {
    pub bright: f32,
    /// อยู่นอกทางช้างเผือก เห็นกาแล็กซีจางๆ แทนดาว
    pub deep: bool,
    /// ดาวฤกษ์ประจำระบบ (ทิศ, รัศมีเชิงมุม, สี)
    pub sun: Option<(Vec3, f32, Rgb)>,
    /// หมุนแคตตาล็อกดาว เพราะกลุ่มดาวจากที่ไกลๆ ไม่เหมือนที่เห็นจากโลก
    pub turn: Mat3,
    /// หลุมดำที่จุดกำเนิด (ความสว่างของจาน)
    pub hole: Option<f32>,
}

/// ยานของผู้เล่นในหนึ่งเฟรม ทุกทิศอยู่ในแกนของยาน
pub struct Craft<'a> {
    pub look: &'a Look,
    /// ทิศไปหาดวงอาทิตย์
    pub light: Vec3,
    pub ambient: f32,
    /// แกนของยานเป็นแกนของโลก
    pub turn: Mat3,
    /// ดาวที่ใกล้ที่สุด ใช้เป็นเงาสะท้อน (ทิศ, ไซน์ของรัศมีเชิงมุม, สี)
    pub planet: Option<(Vec3, f32, Rgb)>,
    pub power: f32,
}

/// ด้านของแผนที่เงายาน (จุด) ตามระดับความละเอียด
const SHADE: [i32; 3] = [1024, 2048, 4096];

/// ภาพแสงฟุ้งสามขนาด ขนาดละสองผืนสำหรับเบลอแนวนอนกับแนวตั้ง
struct Bloom {
    /// สำเนาของภาพบนจอ
    shot: glow::Texture,
    steps: [[Half; 2]; 3],
    size: (i32, i32),
}

pub struct Renderer {
    gl: Gl,
    /// นำหน้า assets ว่างไว้ให้เบราว์เซอร์ใช้ <base> ของหน้า จึงวางเว็บใต้โฟลเดอร์ย่อยได้
    base: String,
    sphere_mesh: Mesh,
    empty: glow::VertexArray,
    sky: Program,
    hole: Program,
    /// ตามชุดผิวของ [`shaders::SPHERE_SETS`]
    sphere: [Program; 3],
    air: Program,
    dot: Program,
    line: Program,
    tri: Program,
    ring: Program,
    fog: Program,
    tunnel: Program,
    paste: Program,
    hull: Program,
    shade: Program,
    hull_mesh: Mesh,
    shade_map: (glow::Framebuffer, glow::Texture),
    bright: Program,
    blur: Program,
    lens: Program,
    haze: Option<Bloom>,
    /// ความละเอียดของผิวและแสง 0 เบา 1 เต็ม 2 สูงสุด
    rich: u8,
    half: Option<Half>,
    noise: glow::Texture,
    dots: Mesh,
    lines: Mesh,
    tris: Mesh,
    stars: Program,
    star_mesh: Rc<Cell<Option<Mesh>>>,
    /// จอใหญ่พอและการ์ดจอรับภาพ 4096 จุดได้
    fine: bool,
    clouds: HashMap<String, Mesh>,
    textures: HashMap<&'static str, Texture>,
    blank: glow::Texture,
    aniso: f32,
    /// ถามได้ว่าคอมไพล์เสร็จหรือยังโดยไม่ต้องหยุดรอ
    parallel: bool,
    data: Vec<f32>,
}

fn bytes(v: &[f32]) -> &[u8] {
    // SAFETY: f32 ไม่มีช่องว่างในหน่วยความจำ และ u8 จัดแนวได้ทุกตำแหน่ง
    unsafe { std::slice::from_raw_parts(v.as_ptr().cast(), std::mem::size_of_val(v)) }
}

impl Renderer {
    /// คืน Err พร้อมเหตุผลถ้าเบราว์เซอร์ไม่มี WebGL2 หรือคอมไพล์ shader ไม่ผ่าน
    pub fn new(canvas: &HtmlCanvasElement, base: &str) -> Result<Self, String> {
        let options = js_sys::Object::new();
        for (k, v) in [("antialias", true), ("alpha", false)] {
            let _ = js_sys::Reflect::set(&options, &k.into(), &v.into());
        }
        let _ = js_sys::Reflect::set(&options, &"powerPreference".into(), &"high-performance".into());
        let raw = canvas
            .get_context_with_context_options("webgl2", &options)
            .ok()
            .flatten()
            .and_then(|c| c.dyn_into::<WebGl2RenderingContext>().ok())
            .ok_or("เบราว์เซอร์นี้ไม่รองรับ WebGL2")?;
        let gl = Rc::new(glow::Context::from_webgl2_context(raw));
        use shaders::*;
        // SAFETY: เรียก WebGL ผ่าน context ที่เพิ่งสร้าง ทุก object เป็นของ context นี้
        unsafe {
            let aniso = if gl.supported_extensions().contains("EXT_texture_filter_anisotropic") {
                gl.get_parameter_f32(glow::MAX_TEXTURE_MAX_ANISOTROPY_EXT).min(8.0)
            } else {
                0.0
            };
            let parallel = gl.supported_extensions().contains("KHR_parallel_shader_compile");
            let blank = gl.create_texture()?;
            gl.bind_texture(glow::TEXTURE_2D, Some(blank));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA as i32,
                1,
                1,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&[0, 0, 0, 255])),
            );
            let r = Self {
                sphere_mesh: sphere_mesh(&gl)?,
                empty: gl.create_vertex_array()?,
                sky: program(&gl, &[FULL_VS], &[NOISE, STARFIELD, SKY_FS])?,
                hole: program(&gl, &[FULL_VS], &[NOISE, STARFIELD, HOLE_FS])?,
                sphere: [
                    program(&gl, &[NOISE, SPHERE_VS], &[SPHERE_SETS[0], NOISE, SPHERE_FS])?,
                    program(&gl, &[NOISE, SPHERE_VS], &[SPHERE_SETS[1], NOISE, SPHERE_FS])?,
                    program(&gl, &[NOISE, SPHERE_VS], &[SPHERE_SETS[2], NOISE, SPHERE_FS])?,
                ],
                air: program(&gl, &[NOISE, SPHERE_VS], &[AIR_FS])?,
                dot: program(&gl, &[DOT_VS], &[DOT_FS])?,
                line: program(&gl, &[LINE_VS], &[LINE_FS])?,
                tri: program(&gl, &[TRI_VS], &[TRI_FS])?,
                ring: program(&gl, &[RING_VS], &[NOISE, RING_FS])?,
                fog: program(&gl, &[FOG_VS], &[NOISE, FOG_FS])?,
                tunnel: program(&gl, &[FULL_VS], &[NOISE, TUNNEL_FS])?,
                paste: program(&gl, &[FULL_VS], &[PASTE_FS])?,
                hull: program(&gl, &[HULL_VS], &[NOISE, HULL_FS])?,
                shade: program(&gl, &[SHADE_VS], &[SHADE_FS])?,
                hull_mesh: hull_mesh(&gl)?,
                shade_map: shade_map(&gl, SHADE[1])?,
                bright: program(&gl, &[FULL_VS], &[BRIGHT_FS])?,
                blur: program(&gl, &[FULL_VS], &[BLUR_FS])?,
                lens: program(&gl, &[FULL_VS], &[GLOW_FS])?,
                haze: None,
                rich: 1,
                half: None,
                noise: noise::texture(&gl)?,
                dots: stream(&gl, &[4, 4, 1], true)?,
                lines: stream(&gl, &[3, 3, 4, 4, 1], true)?,
                tris: stream(&gl, &[3, 3, 4], false)?,
                stars: program(&gl, &[STAR_VS], &[STAR_FS])?,
                star_mesh: load_stars(&gl, base),
                fine: gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE) >= 4096
                    && canvas.client_width().min(canvas.client_height()) >= 520,
                clouds: HashMap::new(),
                textures: HashMap::new(),
                blank,
                aniso,
                parallel,
                data: Vec::new(),
                base: base.to_string(),
                gl,
            };
            Ok(r)
        }
    }

    /// โปรแกรมที่ภาพแรกต้องใช้
    fn first(&self) -> [&Program; 9] {
        [&self.sky, &self.sphere[0], &self.air, &self.dot, &self.line, &self.tri, &self.stars, &self.hull, &self.shade]
    }

    /// คอมไพล์เสร็จแล้วหรือยัง ถามได้โดยหน้าเว็บไม่ค้าง เบราว์เซอร์ที่ตอบไม่ได้ถือว่าเสร็จ แล้วไปรอใน `verify`
    pub fn compiled(&self) -> bool {
        // SAFETY: ถามสถานะของโปรแกรมใน context เดียวกัน
        !self.parallel || self.first().iter().all(|p| unsafe { self.gl.get_program_completion_status(p.id) })
    }

    /// ตรวจว่า shader ใช้ได้ทุกตัว
    pub fn verify(&self) -> Result<(), String> {
        self.first().iter().try_for_each(|p| p.check(&self.gl))
    }

    /// เลือกความละเอียดของผิวและแสง สร้างแผนที่เงาใหม่เมื่อเปลี่ยน
    pub fn set_rich(&mut self, rich: u8) {
        let rich = rich.min(2);
        if rich == self.rich {
            return;
        }
        // SAFETY: สร้างและลบ object ของ context นี้ ลบของเก่าหลังสร้างของใหม่สำเร็จ
        unsafe {
            if let Ok(map) = shade_map(&self.gl, SHADE[rich as usize]) {
                self.gl.delete_framebuffer(self.shade_map.0);
                self.gl.delete_texture(self.shade_map.1);
                self.shade_map = map;
                self.rich = rich;
            }
        }
    }

    /// บวกแสงฟุ้งรอบของสว่างลงบนภาพที่วาดเสร็จแล้ว
    pub fn bloom(&mut self, size: (i32, i32)) {
        if self.rich == 0 {
            return;
        }
        let gl = self.gl.clone();
        // SAFETY: ดู `layer`
        unsafe {
            if self.haze.as_ref().is_none_or(|b| b.size != size) {
                if let Some(b) = self.haze.take() {
                    gl.delete_texture(b.shot);
                    for h in b.steps.iter().flatten() {
                        gl.delete_framebuffer(h.frame);
                        gl.delete_texture(h.tex);
                    }
                }
                self.haze = haze(&gl, size).ok();
            }
            let Some(b) = &self.haze else { return };
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(b.shot));
            gl.copy_tex_sub_image_2d(glow::TEXTURE_2D, 0, 0, 0, 0, 0, size.0, size.1);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.empty));
            let mut from = (b.shot, size);
            for [x, y] in &b.steps {
                let small = vec2(1.0 / x.size.0 as f32, 1.0 / x.size.1 as f32);
                let first = from.1 == size;
                let turns = [
                    (
                        if first { &self.bright } else { &self.blur },
                        x,
                        from.0,
                        if first { small * 0.25 } else { small * vec2(0.5, 0.0) },
                    ),
                    (&self.blur, y, x.tex, small * vec2(0.0, 1.0)),
                    (&self.blur, x, y.tex, small * vec2(1.0, 0.0)),
                    (&self.blur, y, x.tex, small * vec2(0.0, 1.0)),
                ];
                for (p, to, tex, cell) in turns {
                    gl.bind_framebuffer(glow::FRAMEBUFFER, Some(to.frame));
                    gl.viewport(0, 0, to.size.0, to.size.1);
                    gl.use_program(Some(p.id));
                    bind(&gl, 0, tex);
                    p.int(&gl, "uTex", 0);
                    p.vec2(&gl, "uCell", cell);
                    gl.draw_arrays(glow::TRIANGLES, 0, 3);
                }
                from = (y.tex, y.size);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, size.0, size.1);
            gl.enable(glow::BLEND);
            // ส่วนที่สว่างอยู่แล้วได้รับน้อยลง ดาวดวงใหญ่จึงไม่ขาวโพลน
            gl.blend_func(glow::ONE_MINUS_DST_COLOR, glow::ONE);
            let p = &self.lens;
            gl.use_program(Some(p.id));
            for (i, name) in ["uTex", "uTex2", "uTex3"].into_iter().enumerate() {
                bind(&gl, i as u32, b.steps[i][1].tex);
                p.int(&gl, name, i as i32);
            }
            p.float(&gl, "uK", 0.24);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            for i in 0..3 {
                bind(&gl, i, self.blank);
            }
            gl.disable(glow::BLEND);
            gl.bind_vertex_array(None);
        }
    }

    /// ทิ้งกลุ่มจุดของฉากก่อนหน้า
    pub fn forget_clouds(&mut self) {
        for (_, m) in self.clouds.drain() {
            // SAFETY: ลบ object ที่สร้างจาก context นี้และไม่ได้ใช้แล้ว
            unsafe {
                self.gl.delete_vertex_array(m.vao);
                self.gl.delete_buffer(m.buffer);
            }
        }
        // ภาพ 4K กินหน่วยความจำการ์ดจอภาพละราว 40 MB จึงไม่เก็บข้ามฉาก
        self.textures.retain(|name, t| {
            let keep = !name.ends_with("-4k") || *name == "milkyway-4k" || !t.ready.get();
            if !keep {
                // SAFETY: เหมือนด้านบน
                unsafe { self.gl.delete_texture(t.id) };
            }
            keep
        });
    }

    /// ล้างจอแล้ววาดท้องฟ้า
    pub fn sky(&mut self, s: &Sky, v: &View, size: (i32, i32), time: f32, quality: f32) {
        let gl = self.gl.clone();
        self.texture("milkyway");
        let map = self.sharpen("milkyway", true);
        let per_unit = size.1 as f32 / (2.0 * v.tan.y);
        // SAFETY: ทุก object ที่ผูกเป็นของ context นี้ และขนาดข้อมูลตรงกับที่ประกาศไว้ตอนสร้าง
        unsafe {
            gl.viewport(0, 0, size.0, size.1);
            gl.clear_color(0.0, 0.0, 0.0, 1.0);
            gl.depth_mask(true);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.disable(glow::BLEND);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.bind_vertex_array(Some(self.empty));
            let p = if s.hole.is_some() { &self.hole } else { &self.sky };
            gl.use_program(Some(p.id));
            p.vec3(&gl, "uRight", v.right);
            p.vec3(&gl, "uUp", v.up);
            p.vec3(&gl, "uFwd", v.fwd);
            p.vec2(&gl, "uTan", v.tan);
            p.vec2(&gl, "uShift", Vec2::ZERO);
            bind(&gl, 0, map.0);
            p.int(&gl, "uSky", 0);
            p.mat3(&gl, "uEqu", te_scenes::starmap::to_equatorial());
            p.float(&gl, "uDeep", s.deep as u8 as f32);
            p.float(&gl, "uPixel", if s.hole.is_some() { 1.3 } else { 1.0 } * quality.max(1.0) / per_unit);
            p.float(&gl, "uExpose", if s.hole.is_some() { 2.2 } else { 1.0 });
            if let Some(disk) = s.hole {
                p.vec3(&gl, "uEye", v.eye);
                p.float(&gl, "uTime", time);
                p.float(&gl, "uDisk", disk);
                p.float(&gl, "uBeam", 1.0);
                p.float(&gl, "uHasSource", 0.0);
                p.vec3(&gl, "uSource", -Vec3::Z);
                p.float(&gl, "uMass", 1.0);
                p.int(&gl, "uSteps", (100.0 + 130.0 * quality) as i32);
            } else {
                p.float(&gl, "uBright", s.bright);
                let (d, r, c) = s.sun.unwrap_or((Vec3::Y, 0.0, [1.0; 3]));
                p.vec4(&gl, "uSun", [d.x, d.y, d.z, r]);
                p.vec3(&gl, "uSunC", c.into());
            }
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            if let (None, false, Some(mesh)) = (s.hole, s.deep, self.star_mesh.get()) {
                let p = &self.stars;
                let back = s.turn.transpose();
                gl.enable(glow::BLEND);
                gl.blend_func(glow::ONE, glow::ONE);
                gl.use_program(Some(p.id));
                p.vec3(&gl, "uRight", back * v.right);
                p.vec3(&gl, "uUp", back * v.up);
                p.vec3(&gl, "uFwd", back * v.fwd);
                p.vec2(&gl, "uTan", v.tan);
                p.vec2(&gl, "uShift", Vec2::ZERO);
                p.float(&gl, "uBright", s.bright);
                p.float(&gl, "uPx", (per_unit / 1250.0).clamp(0.7, 2.6));
                p.float(&gl, "uLimit", 5.4);
                gl.bind_vertex_array(Some(mesh.vao));
                gl.draw_arrays(glow::POINTS, 0, mesh.count);
                gl.disable(glow::BLEND);
            }
        }
    }

    /// วาดหนึ่งชั้นทับของเดิม ชั้นที่วาดทีหลังบังชั้นก่อนหน้าเสมอ
    pub fn layer(&mut self, f: &Frame, v: &View, size: (i32, i32), time: f32, quality: f32) {
        let gl = self.gl.clone();
        let per_unit = size.1 as f32 / (2.0 * v.tan.y);
        for s in &f.spheres {
            // ภาพ 2048 จุดพอดีเมื่อรัศมีบนจอราว 330 พิกเซล ใหญ่กว่านั้นจึงขอภาพละเอียด
            let big = s.scale.max_element() * per_unit / (v.eye - s.pos).length().max(0.01) > 260.0;
            let names: &[&'static str] = match s.mat {
                Mat::Tex { name, .. } | Mat::Clouds(name) => &[name],
                Mat::Earth => &["earth", "earth-night"],
                _ => &[],
            };
            for name in names {
                self.texture(name);
                self.sharpen(name, big);
            }
        }
        if f.rings.iter().any(|r| r.kind == RingKind::Saturn) {
            self.texture("saturn-ring");
        }
        // SAFETY: ทุก object ที่ผูกเป็นของ context นี้ และขนาดข้อมูลตรงกับที่ประกาศไว้ตอนสร้าง
        unsafe {
            gl.depth_mask(true);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            self.spheres(f, v, time);

            // ผิวทึบก่อน แล้วค่อยผิวโปร่ง
            self.triangles(f, v, true);
            gl.enable(glow::BLEND);
            gl.depth_mask(false);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.veils(f, v, time);
            self.triangles(f, v, false);
            self.fogs(f, v, size, time, quality);

            gl.blend_func(glow::ONE, glow::ONE);
            self.point_clouds(f, v, size);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            self.draw_rings(f, v, time);
            self.draw_lines(f, v, size);
            gl.blend_func(glow::ONE, glow::ONE);
            self.airs(f, v);
            self.draw_dots(f, v, size);
            gl.depth_mask(true);
            gl.bind_vertex_array(None);
        }
    }

    /// วาดยานของผู้เล่นกับแสงไฟใน `glow` ทับทุกชั้น
    pub fn craft(&mut self, c: &Craft, glow: &Frame, v: &View, size: (i32, i32), time: f32) {
        let gl = self.gl.clone();
        let sky = self.texture("milkyway").0;
        let sun = sun_view(c.light);
        // SAFETY: ดู `layer`
        unsafe {
            gl.disable(glow::BLEND);
            gl.enable(glow::DEPTH_TEST);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(true);
            gl.bind_vertex_array(Some(self.hull_mesh.vao));

            // ความลึกจากมุมของดวงอาทิตย์ ผูกภาพเปล่าไว้ก่อนเพื่อไม่ให้อ่านและเขียนภาพเดียวกัน
            bind(&gl, 1, self.blank);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.shade_map.0));
            let side = SHADE[self.rich as usize];
            gl.viewport(0, 0, side, side);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::POLYGON_OFFSET_FILL);
            gl.polygon_offset(2.0, 3.0);
            gl.use_program(Some(self.shade.id));
            self.shade.mat4(&gl, "uVP", sun);
            gl.draw_arrays(glow::TRIANGLES, 0, self.hull_mesh.count);
            gl.disable(glow::POLYGON_OFFSET_FILL);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, size.0, size.1);
            gl.clear(glow::DEPTH_BUFFER_BIT);

            let (p, l) = (&self.hull, c.look);
            gl.use_program(Some(p.id));
            p.mat4(&gl, "uVP", v.vp);
            p.mat4(&gl, "uSunVP", sun);
            p.vec3(&gl, "uEye", v.eye);
            p.vec3(&gl, "uL", c.light);
            for (name, rgb) in [
                ("uPaint", l.paint),
                ("uDark", l.dark),
                ("uAccent", l.accent),
                ("uAlt", l.alt),
                ("uGlow", l.light),
                ("uEngine", l.engine),
            ] {
                p.vec3(&gl, name, rgb.into());
            }
            p.float(&gl, "uMetal", l.metal);
            p.int(&gl, "uPattern", l.pattern as i32);
            p.int(&gl, "uRich", self.rich.into());
            p.int(&gl, "uTaps", if self.rich > 1 { 5 } else { 3 });
            p.float(&gl, "uAmbient", c.ambient);
            p.float(&gl, "uPower", c.power);
            p.float(&gl, "uTime", time);
            let (dir, wide, rgb) = c.planet.unwrap_or((Vec3::Y, 0.0, [0.0; 3]));
            p.vec4(&gl, "uPlanet", [dir.x, dir.y, dir.z, wide]);
            p.vec3(&gl, "uPlanetC", rgb.into());
            p.mat3(&gl, "uEqu", te_scenes::starmap::to_equatorial() * c.turn);
            bind(&gl, 1, self.shade_map.1);
            p.int(&gl, "uShadow", 1);
            bind(&gl, 0, sky);
            p.int(&gl, "uSky", 0);
            gl.draw_arrays(glow::TRIANGLES, 0, self.hull_mesh.count);
            bind(&gl, 1, self.blank);

            gl.active_texture(glow::TEXTURE0);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE);
            gl.depth_mask(false);
            self.draw_dots(glow, v, size);
            gl.depth_mask(true);
            gl.bind_vertex_array(None);
        }
    }

    /// อุโมงค์วาร์ปทับทั้งจอ `k` คือความทึบ 0–1
    pub fn tunnel(&self, k: f32, time: f32, aspect: f32) {
        let (gl, p) = (&self.gl, &self.tunnel);
        // SAFETY: ดู `layer`
        unsafe {
            gl.disable(glow::DEPTH_TEST);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
            gl.use_program(Some(p.id));
            gl.bind_vertex_array(Some(self.empty));
            p.float(gl, "uK", k);
            p.float(gl, "uTime", time);
            p.float(gl, "uAspect", aspect);
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.bind_vertex_array(None);
        }
    }

    /// เตรียมผืนครึ่งความละเอียดให้พอดีกับจอ
    unsafe fn half(&mut self, size: (i32, i32)) -> Option<Half> {
        // ระดับสูงสุดวาดก๊าซเต็มความละเอียด
        let cut = if self.rich > 1 { 1 } else { 2 };
        let want = ((size.0 + cut - 1) / cut, (size.1 + cut - 1) / cut);
        if let Some(h) = self.half.filter(|h| h.size == want) {
            return Some(h);
        }
        let gl = &self.gl;
        // SAFETY: สร้างและลบ object ของ context นี้
        unsafe {
            if let Some(h) = self.half.take() {
                gl.delete_framebuffer(h.frame);
                gl.delete_texture(h.tex);
            }
            let (frame, tex) = (gl.create_framebuffer().ok()?, gl.create_texture().ok()?);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::RGBA8, want.0, want.1);
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            self.half = Some(Half { frame, tex, size: want });
        }
        self.half
    }

    unsafe fn fogs(&mut self, f: &Frame, v: &View, size: (i32, i32), time: f32, quality: f32) {
        if f.fogs.is_empty() {
            return;
        }
        // SAFETY: ดู `layer`
        let Some(half) = (unsafe { self.half(size) }) else { return };
        let (gl, p) = (&self.gl, &self.fog);
        // SAFETY: ดู `layer`
        unsafe {
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(half.frame));
            gl.viewport(0, 0, half.size.0, half.size.1);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.disable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::FRONT);
            gl.use_program(Some(p.id));
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_3D, Some(self.noise));
            p.int(gl, "uNoise", 2);
            p.mat4(gl, "uVP", v.vp);
            p.vec3(gl, "uEye", v.eye);
            p.float(gl, "uTime", time);
            p.int(gl, "uSteps", (26.0 + 38.0 * quality) as i32);
            for g in &f.fogs {
                let (kind, heat) = match g.kind {
                    FogKind::Planetary => (0, 0.0),
                    FogKind::Emission => (1, 0.0),
                    FogKind::Remnant(h) => (2, h),
                    FogKind::Disk => (3, 0.0),
                    FogKind::Kilonova(h) => (4, h),
                };
                p.int(gl, "uKind", kind);
                p.float(gl, "uHeat", heat);
                p.float(gl, "uPower", g.power);
                p.vec3(gl, "uPos", g.pos);
                p.float(gl, "uR", g.r);
                p.mat3(gl, "uRot", Mat3::from_quat(g.rot));
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
            gl.disable(glow::CULL_FACE);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, size.0, size.1);
            let p = &self.paste;
            gl.use_program(Some(p.id));
            gl.bind_vertex_array(Some(self.empty));
            bind(gl, 0, half.tex);
            p.int(gl, "uTex", 0);
            p.vec2(gl, "uCell", vec2(1.0 / half.size.0 as f32, 1.0 / half.size.1 as f32));
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.enable(glow::DEPTH_TEST);
        }
    }

    unsafe fn sphere_uniforms(&self, p: &Program, s: &Sphere, f: &Frame, v: &View, time: f32) {
        let gl = &self.gl;
        p.int(gl, "uThree", 3);
        p.int(gl, "uCells", 27);
        p.int(gl, "uRich", self.rich.into());
        p.mat4(gl, "uVP", v.vp);
        p.vec3(gl, "uPos", s.pos);
        p.vec3(gl, "uScale", s.scale);
        p.mat3(gl, "uRot", Mat3::from_quat(s.rot));
        p.float(gl, "uLumpy", s.lumpy);
        p.float(gl, "uSeed", s.seed);
        p.float(gl, "uGrow", 1.0);
        p.vec3(gl, "uEye", v.eye);
        p.vec3(gl, "uLight", s.lit_from.unwrap_or(f.light));
        p.float(gl, "uAmbient", f.ambient);
        p.float(gl, "uTime", time);
        p.vec4(gl, "uShade", s.shade.map_or([0.0; 4], |q| q.to_array()));
        let (a, b) = s.umbra.unwrap_or((-1.0, -1.0));
        p.vec2(gl, "uUmbra", vec2(a, b));
        p.vec3(gl, "uDusk", s.dusk.into());
        let (c, h) = s.air.unwrap_or(([0.0; 3], 0.0));
        p.vec4(gl, "uAir", [c[0], c[1], c[2], h]);
        p.float(gl, "uCut", s.cut as u8 as f32);
        p.float(gl, "uHasRing", s.ring.is_some() as u8 as f32);
        let r = s.ring.unwrap_or((0.0, 0.0));
        p.vec2(gl, "uRing", vec2(r.0, r.1));
        let set = |kind: i32, c1: Rgb, c2: Rgb, alpha: f32| {
            p.int(gl, "uKind", kind);
            p.vec3(gl, "uC1", c1.into());
            p.vec3(gl, "uC2", c2.into());
            p.float(gl, "uAlpha", alpha);
        };
        let none = [0.0; 3];
        let mut tex = (self.blank, false);
        let mut tex2 = self.blank;
        let mut tex3 = (self.blank, false);
        match s.mat {
            Mat::Flat(c) => set(0, c, none, 1.0),
            Mat::Glow(c) => set(10, c, none, 1.0),
            Mat::Tex { name, tint, lon0 } => {
                // ระหว่างรอโหลดภาพ ใช้สีเทาอมสีของดาว
                set(1, tint, tint.map(|v| v * 0.35), 1.0);
                p.float(gl, "uLon0", lon0.to_radians());
                tex = self.loaded(name);
            }
            Mat::Earth => {
                set(7, none, none, 1.0);
                p.float(gl, "uLon0", -std::f32::consts::PI);
                tex = self.loaded("earth");
                tex2 = self.loaded("earth-night").0;
                tex3 = self.loaded("earth-clouds");
            }
            Mat::Clouds(name) => {
                let solid = if name == "earth-clouds" { 0.0 } else { 1.0 };
                set(8, none, [solid; 3], 1.0);
                p.float(gl, "uLon0", -std::f32::consts::PI);
                tex = self.loaded(name);
            }
            Mat::Rock(a, b) => set(2, a, b, 1.0),
            Mat::Ice(a, b) => set(3, a, b, 1.0),
            Mat::Gas(a, b) => set(4, a, b, 1.0),
            Mat::Star(c, spots) => set(5, c, [spots, 0.0, 0.0], 1.0),
            Mat::Lava(c) => set(9, c, none, 1.0),
            Mat::Ghost(c, a) => set(6, c, none, a),
            Mat::Cmb => set(11, none, none, 1.0),
        }
        p.float(gl, "uHasTex", tex.1 as u8 as f32);
        let grain = match s.mat {
            Mat::Tex { name: "jupiter" | "saturn" | "uranus" | "neptune" | "venus-atmo", .. } => 2,
            Mat::Tex { .. } | Mat::Earth => 1,
            _ => 0,
        };
        p.int(gl, "uGrain", grain);
        p.int(gl, "uTex", 0);
        p.int(gl, "uTex2", 1);
        p.int(gl, "uTex3", 3);
        // เมฆไหลช้ากว่าพื้นเท่ากับใน `body::real`
        p.vec2(gl, "uVeil", vec2(time * 0.0006, tex3.1 as u8 as f32));
        // SAFETY: ผูก texture ของ context นี้
        unsafe {
            bind(gl, 3, tex3.0);
            bind(gl, 1, tex2);
            bind(gl, 0, tex.0);
        }
    }

    unsafe fn spheres(&self, f: &Frame, v: &View, time: f32) {
        let gl = &self.gl;
        // SAFETY: ดู `layer`
        unsafe {
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            for s in f.spheres.iter().filter(|s| !is_veil(s)) {
                let p = &self.sphere[match s.mat {
                    Mat::Rock(..) | Mat::Ice(..) => 1,
                    Mat::Gas(..) | Mat::Star(..) | Mat::Lava(_) | Mat::Cmb => 2,
                    _ => 0,
                }];
                gl.use_program(Some(p.id));
                self.sphere_uniforms(p, s, f, v, time);
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
        }
    }

    /// ชั้นเมฆและเปลือกโปร่ง
    unsafe fn veils(&self, f: &Frame, v: &View, time: f32) {
        let gl = &self.gl;
        // SAFETY: ดู `layer`
        unsafe {
            gl.use_program(Some(self.sphere[0].id));
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            gl.enable(glow::CULL_FACE);
            for s in f.spheres.iter().filter(|s| is_veil(s)) {
                let ghost = matches!(s.mat, Mat::Ghost(..));
                let inside = ((v.eye - s.pos) / s.scale).length() < 1.0;
                gl.cull_face(if inside { glow::FRONT } else { glow::BACK });
                gl.blend_func(glow::ONE, if ghost { glow::ONE } else { glow::ONE_MINUS_SRC_ALPHA });
                self.sphere_uniforms(&self.sphere[0], s, f, v, time);
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
            gl.disable(glow::CULL_FACE);
            gl.blend_func(glow::ONE, glow::ONE_MINUS_SRC_ALPHA);
        }
    }

    unsafe fn airs(&self, f: &Frame, v: &View) {
        let gl = &self.gl;
        // SAFETY: ดู `layer`
        unsafe {
            gl.use_program(Some(self.air.id));
            gl.bind_vertex_array(Some(self.sphere_mesh.vao));
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            for s in &f.spheres {
                let Some((c, h)) = s.air else { continue };
                let p = &self.air;
                p.mat4(gl, "uVP", v.vp);
                p.vec3(gl, "uPos", s.pos);
                p.vec3(gl, "uScale", s.scale);
                p.mat3(gl, "uRot", Mat3::from_quat(s.rot));
                p.float(gl, "uLumpy", 0.0);
                p.float(gl, "uGrow", 1.0 + h * 3.2);
                p.vec3(gl, "uEye", v.eye);
                p.vec3(gl, "uLight", s.lit_from.unwrap_or(f.light));
                p.vec4(gl, "uAir", [c[0], c[1], c[2], h]);
                p.int(gl, "uRich", self.rich.into());
                gl.draw_elements(glow::TRIANGLES, self.sphere_mesh.count, glow::UNSIGNED_SHORT, 0);
            }
            gl.disable(glow::CULL_FACE);
        }
    }

    unsafe fn triangles(&mut self, f: &Frame, v: &View, solid: bool) {
        self.data.clear();
        let opaque = |t: &[Vertex]| t.iter().all(|v| v.color[3] > 0.995);
        for t in f.tris.as_chunks::<3>().0.iter().filter(|t| opaque(t.as_slice()) == solid) {
            for q in t {
                self.data.extend(q.pos.to_array());
                self.data.extend(q.normal.to_array());
                self.data.extend(q.color);
            }
        }
        if self.data.is_empty() {
            return;
        }
        let gl = &self.gl;
        let p = &self.tri;
        // SAFETY: ดู `layer`
        unsafe {
            gl.use_program(Some(p.id));
            p.mat4(gl, "uVP", v.vp);
            p.vec3(gl, "uLight", f.light);
            p.vec3(gl, "uEye", v.eye);
            p.float(gl, "uAmbient", f.ambient);
            p.int(gl, "uRich", self.rich.into());
            upload(gl, &self.tris, &self.data);
            gl.draw_arrays(glow::TRIANGLES, 0, (self.data.len() / 10) as i32);
        }
    }

    unsafe fn dot_uniforms(&self, v: &View, size: (i32, i32)) {
        let (gl, p) = (&self.gl, &self.dot);
        // SAFETY: ดู `layer`
        unsafe { gl.use_program(Some(p.id)) };
        p.mat4(gl, "uVP", v.vp);
        p.vec3(gl, "uRight", v.right);
        p.vec3(gl, "uUp", v.up);
        p.vec3(gl, "uEye", v.eye);
        p.float(gl, "uPx", v.tan.y * 2.0 / size.1 as f32);
    }

    unsafe fn point_clouds(&mut self, f: &Frame, v: &View, size: (i32, i32)) {
        for c in &f.clouds {
            let key = c.kind.key();
            if !self.clouds.contains_key(&key)
                && let Some(mesh) = self.build_cloud(&c.kind)
            {
                self.clouds.insert(key.clone(), mesh);
            }
            let Some(mesh) = self.clouds.get(&key) else { continue };
            let (gl, p) = (&self.gl, &self.dot);
            // SAFETY: ดู `layer`
            unsafe {
                self.dot_uniforms(v, size);
                p.mat4(gl, "uModel", c.model);
                let scale = c.model.to_scale_rotation_translation().0;
                p.float(gl, "uScaleK", (scale.x + scale.y + scale.z) / 3.0);
                p.float(gl, "uAlpha", c.alpha);
                p.float(gl, "uTime", c.time);
                gl.bind_vertex_array(Some(mesh.vao));
                gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, mesh.count);
            }
        }
    }

    fn build_cloud(&self, kind: &CloudKind) -> Option<Mesh> {
        let pts = kind.generate();
        let mut data = Vec::with_capacity(pts.len() * 9);
        for p in &pts {
            data.extend([p.pos.x, p.pos.y, p.pos.z, p.size]);
            data.extend(p.color);
            data.push(p.spin);
        }
        // SAFETY: ดู `layer`
        unsafe {
            let mut mesh = stream(&self.gl, &[4, 4, 1], true).ok()?;
            upload(&self.gl, &mesh, &data);
            mesh.count = pts.len() as i32;
            Some(mesh)
        }
    }

    unsafe fn draw_dots(&mut self, f: &Frame, v: &View, size: (i32, i32)) {
        if f.dots.is_empty() {
            return;
        }
        self.data.clear();
        for d in &f.dots {
            self.data.extend([d.pos.x, d.pos.y, d.pos.z, d.size]);
            self.data.extend(d.color);
            self.data.push(0.0);
        }
        let (gl, p) = (&self.gl, &self.dot);
        // SAFETY: ดู `layer`
        unsafe {
            self.dot_uniforms(v, size);
            p.mat4(gl, "uModel", Mat4::IDENTITY);
            p.float(gl, "uScaleK", 1.0);
            p.float(gl, "uAlpha", 1.0);
            p.float(gl, "uTime", 0.0);
            upload(gl, &self.dots, &self.data);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, f.dots.len() as i32);
        }
    }

    unsafe fn draw_lines(&mut self, f: &Frame, v: &View, size: (i32, i32)) {
        if f.lines.is_empty() {
            return;
        }
        self.data.clear();
        // ความหนาเส้นกำหนดที่จอสูงราว 900 จุด
        let k = (size.1 as f32 / 900.0).clamp(0.8, 2.4);
        for l in &f.lines {
            self.data.extend(l.a.to_array());
            self.data.extend(l.b.to_array());
            self.data.extend(l.ca);
            self.data.extend(l.cb);
            self.data.push(l.width * k);
        }
        let (gl, p) = (&self.gl, &self.line);
        // SAFETY: ดู `layer`
        unsafe {
            gl.use_program(Some(p.id));
            p.mat4(gl, "uVP", v.vp);
            p.vec2(gl, "uView", vec2(size.0 as f32, size.1 as f32));
            upload(gl, &self.lines, &self.data);
            gl.draw_arrays_instanced(glow::TRIANGLE_STRIP, 0, 4, f.lines.len() as i32);
        }
    }

    unsafe fn draw_rings(&self, f: &Frame, v: &View, time: f32) {
        let (gl, p) = (&self.gl, &self.ring);
        // SAFETY: ดู `layer`
        unsafe {
            gl.use_program(Some(p.id));
            gl.bind_vertex_array(Some(self.empty));
            p.mat4(gl, "uVP", v.vp);
            p.vec3(gl, "uLight", f.light);
            p.vec3(gl, "uEye", v.eye);
            p.float(gl, "uTime", time);
            p.int(gl, "uRich", self.rich.into());
            p.int(gl, "uTex", 0);
            let tex = self.loaded("saturn-ring");
            bind(gl, 0, tex.0);
            p.float(gl, "uHasTex", tex.1 as u8 as f32);
            for r in &f.rings {
                let (kind, c) = match r.kind {
                    RingKind::Saturn => (0, [1.0; 3]),
                    RingKind::Thin(c) => (1, c),
                    RingKind::Hot(c) => (2, c),
                    RingKind::Dust(c) => (3, c),
                    RingKind::Zone(c) => (4, c),
                };
                p.int(gl, "uKind", kind);
                p.vec3(gl, "uC1", c.into());
                p.vec3(gl, "uPos", r.pos);
                p.mat3(gl, "uRot", Mat3::from_quat(r.rot));
                p.float(gl, "uInner", r.inner);
                p.float(gl, "uOuter", r.outer);
                p.float(gl, "uAlpha", r.alpha);
                p.float(gl, "uPlanet", r.planet_r);
                gl.draw_arrays(glow::TRIANGLE_STRIP, 0, 4);
            }
        }
    }

    /// ภาพที่ชัดที่สุดเท่าที่โหลดเสร็จแล้ว
    fn loaded(&self, name: &str) -> (glow::Texture, bool) {
        let fine = FINE.iter().find(|f| f.0 == name).and_then(|f| self.textures.get(f.1));
        fine.filter(|t| t.ready.get())
            .or_else(|| self.textures.get(name))
            .filter(|t| t.ready.get())
            .map_or((self.blank, false), |t| (t.id, true))
    }

    /// ขอภาพ 4K ต่อจากภาพปกติที่โหลดเสร็จแล้ว
    fn sharpen(&mut self, name: &'static str, want: bool) -> (glow::Texture, bool) {
        if want
            && self.fine
            && self.textures.get(name).is_some_and(|t| t.ready.get())
            && let Some((_, hi)) = FINE.iter().find(|f| f.0 == name)
        {
            self.texture(hi);
        }
        self.loaded(name)
    }

    /// เริ่มโหลดภาพเมื่อถูกใช้ครั้งแรก ระหว่างรอใช้ภาพดำ
    fn texture(&mut self, name: &'static str) -> (glow::Texture, bool) {
        if !self.textures.contains_key(name)
            && let Some(t) = self.start_loading(name)
        {
            self.textures.insert(name, t);
        }
        self.loaded(name)
    }

    fn start_loading(&self, name: &'static str) -> Option<Texture> {
        // SAFETY: สร้าง texture ใน context นี้
        let id = unsafe { self.gl.create_texture().ok()? };
        let ready = Rc::new(Cell::new(false));
        let (gl, flag, aniso) = (self.gl.clone(), ready.clone(), self.aniso);
        let url = format!("{}assets/tex/{name}.webp", self.base);
        wasm_bindgen_futures::spawn_local(async move {
            let Some(img) = picture(&url).await else { return };
            // SAFETY: อัปโหลดภาพที่โหลดเสร็จแล้วเข้า texture ของ context เดียวกัน
            unsafe {
                gl.bind_texture(glow::TEXTURE_2D, Some(id));
                gl.tex_image_2d_with_image_bitmap(
                    glow::TEXTURE_2D,
                    0,
                    glow::RGBA as i32,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    &img,
                );
                gl.generate_mipmap(glow::TEXTURE_2D);
                let wrap_x = if name == "saturn-ring" { glow::CLAMP_TO_EDGE } else { glow::REPEAT };
                for (k, v) in [
                    (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
                    (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                    (glow::TEXTURE_WRAP_S, wrap_x),
                    (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
                ] {
                    gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
                }
                if aniso > 1.0 {
                    gl.tex_parameter_f32(glow::TEXTURE_2D, glow::TEXTURE_MAX_ANISOTROPY_EXT, aniso);
                }
            }
            img.close();
            flag.set(true);
        });
        Some(Texture { id, ready })
    }
}

/// โหลดและถอดรหัสภาพนอกเธรดหลัก เกมจึงไม่สะดุดเมื่อภาพใหญ่มาถึง
async fn picture(url: &str) -> Option<ImageBitmap> {
    let window = web_sys::window()?;
    let reply: web_sys::Response = JsFuture::from(window.fetch_with_str(url)).await.ok()?.dyn_into().ok()?;
    if !reply.ok() {
        return None;
    }
    let blob: web_sys::Blob = JsFuture::from(reply.blob().ok()?).await.ok()?.dyn_into().ok()?;
    let o = web_sys::ImageBitmapOptions::new();
    o.set_premultiply_alpha(web_sys::PremultiplyAlpha::None);
    let made = window.create_image_bitmap_with_blob_and_image_bitmap_options(&blob, &o).ok()?;
    JsFuture::from(made).await.ok()?.dyn_into().ok()
}

/// ภาพที่มีฉบับ 4096 × 2048
const FINE: [(&str, &str); 10] = [
    ("milkyway", "milkyway-4k"),
    ("earth", "earth-4k"),
    ("earth-night", "earth-night-4k"),
    ("earth-clouds", "earth-clouds-4k"),
    ("moon", "moon-4k"),
    ("mars", "mars-4k"),
    ("mercury", "mercury-4k"),
    ("venus", "venus-4k"),
    ("jupiter", "jupiter-4k"),
    ("saturn", "saturn-4k"),
];

/// โหลดแคตตาล็อกดาวครั้งเดียว ถ้าโหลดไม่ได้ก็ยังมีทางช้างเผือกกับดาวจางเป็นฉากหลัง
fn load_stars(gl: &Gl, base: &str) -> Rc<Cell<Option<Mesh>>> {
    let slot = Rc::new(Cell::new(None));
    let (gl, out, url) = (gl.clone(), slot.clone(), format!("{base}assets/stars.bin"));
    wasm_bindgen_futures::spawn_local(async move {
        let get = async {
            let reply = JsFuture::from(web_sys::window()?.fetch_with_str(&url)).await.ok()?;
            let reply: web_sys::Response = reply.dyn_into().ok()?;
            if !reply.ok() {
                return None;
            }
            let data = JsFuture::from(reply.array_buffer().ok()?).await.ok()?;
            Some(te_scenes::starmap::decode(&js_sys::Uint8Array::new(&data).to_vec()))
        };
        let Some(stars) = get.await else { return };
        let data: Vec<f32> =
            stars.iter().flat_map(|s| [s.dir.x, s.dir.y, s.dir.z, s.mag, s.color[0], s.color[1], s.color[2]]).collect();
        // SAFETY: สร้าง buffer ใน context เดียวกัน ข้อมูลเรียงตาม attribute ที่ประกาศ
        unsafe {
            if let Ok(mut mesh) = stream(&gl, &[4, 3], false) {
                upload(&gl, &mesh, &data);
                gl.bind_vertex_array(None);
                mesh.count = stars.len() as i32;
                out.set(Some(mesh));
            }
        }
    });
    slot
}

fn is_veil(s: &Sphere) -> bool {
    matches!(s.mat, Mat::Ghost(..) | Mat::Clouds(_))
}

unsafe fn bind(gl: &glow::Context, unit: u32, t: glow::Texture) {
    // SAFETY: ผู้เรียกรับรองว่า texture เป็นของ context นี้
    unsafe {
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, Some(t));
    }
}

impl Program {
    /// รอผลคอมไพล์
    fn check(&self, gl: &glow::Context) -> Result<(), String> {
        // SAFETY: โปรแกรมและ shader สร้างจาก context เดียวกัน
        unsafe {
            if gl.get_program_link_status(self.id) {
                return Ok(());
            }
            let logs = self.parts.map(|s| gl.get_shader_info_log(s)).concat();
            Err(format!("shader: {logs} {}", gl.get_program_info_log(self.id)))
        }
    }
    fn loc(&self, gl: &glow::Context, name: &'static str) -> Option<glow::UniformLocation> {
        // SAFETY: โปรแกรมนี้สร้างจาก context เดียวกัน
        self.at.borrow_mut().entry(name).or_insert_with(|| unsafe { gl.get_uniform_location(self.id, name) }).clone()
    }
    // SAFETY ของทุกฟังก์ชันด้านล่าง: location มาจากโปรแกรมที่กำลังใช้งาน
    fn float(&self, gl: &glow::Context, n: &'static str, v: f32) {
        unsafe { gl.uniform_1_f32(self.loc(gl, n).as_ref(), v) }
    }
    fn int(&self, gl: &glow::Context, n: &'static str, v: i32) {
        unsafe { gl.uniform_1_i32(self.loc(gl, n).as_ref(), v) }
    }
    fn vec2(&self, gl: &glow::Context, n: &'static str, v: Vec2) {
        unsafe { gl.uniform_2_f32(self.loc(gl, n).as_ref(), v.x, v.y) }
    }
    fn vec3(&self, gl: &glow::Context, n: &'static str, v: Vec3) {
        unsafe { gl.uniform_3_f32(self.loc(gl, n).as_ref(), v.x, v.y, v.z) }
    }
    fn vec4(&self, gl: &glow::Context, n: &'static str, v: [f32; 4]) {
        unsafe { gl.uniform_4_f32(self.loc(gl, n).as_ref(), v[0], v[1], v[2], v[3]) }
    }
    fn mat3(&self, gl: &glow::Context, n: &'static str, v: Mat3) {
        unsafe { gl.uniform_matrix_3_f32_slice(self.loc(gl, n).as_ref(), false, &v.to_cols_array()) }
    }
    fn mat4(&self, gl: &glow::Context, n: &'static str, v: Mat4) {
        unsafe { gl.uniform_matrix_4_f32_slice(self.loc(gl, n).as_ref(), false, &v.to_cols_array()) }
    }
}

unsafe fn program(gl: &glow::Context, vs: &[&str], fs: &[&str]) -> Result<Program, String> {
    // SAFETY: สร้างและเชื่อม shader ใน context นี้
    unsafe {
        let id = gl.create_program()?;
        let parts = [gl.create_shader(glow::VERTEX_SHADER)?, gl.create_shader(glow::FRAGMENT_SHADER)?];
        for (sh, text) in parts.into_iter().zip([vs, fs]) {
            gl.shader_source(sh, &format!("{}{}", shaders::HEAD, text.concat()));
            gl.compile_shader(sh);
            gl.attach_shader(id, sh);
        }
        gl.link_program(id);
        Ok(Program { id, parts, at: RefCell::default() })
    }
}

/// buffer ที่เติมข้อมูลใหม่ได้ทุกเฟรม `parts` คือจำนวน f32 ของแต่ละ attribute
unsafe fn stream(gl: &glow::Context, parts: &[i32], instanced: bool) -> Result<Mesh, String> {
    // SAFETY: ตั้งค่า attribute ของ buffer ที่เพิ่งสร้าง
    unsafe {
        let vao = gl.create_vertex_array()?;
        let buffer = gl.create_buffer()?;
        gl.bind_vertex_array(Some(vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
        let stride = parts.iter().sum::<i32>() * 4;
        let mut offset = 0;
        for (i, n) in parts.iter().enumerate() {
            gl.enable_vertex_attrib_array(i as u32);
            gl.vertex_attrib_pointer_f32(i as u32, *n, glow::FLOAT, false, stride, offset);
            if instanced {
                gl.vertex_attrib_divisor(i as u32, 1);
            }
            offset += n * 4;
        }
        Ok(Mesh { vao, buffer, count: 0 })
    }
}

unsafe fn upload(gl: &glow::Context, m: &Mesh, data: &[f32]) {
    // SAFETY: `data` จัดเรียงตาม attribute ที่ประกาศใน `stream`
    unsafe {
        gl.bind_vertex_array(Some(m.vao));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(m.buffer));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(data), glow::DYNAMIC_DRAW);
    }
}

/// ฉายขนานจากทิศดวงอาทิตย์ให้คลุมยานทั้งลำ
fn sun_view(light: Vec3) -> Mat4 {
    let (mid, half, deep) = (Vec3::Z * -4.0, 27.0, 32.0);
    let right = light.any_orthonormal_vector();
    let rows = [right / half, light.cross(right) / half, -light / deep];
    let [x, y, z] =
        [Vec3::X, Vec3::Y, Vec3::Z].map(|a| glam::vec4(rows[0].dot(a), rows[1].dot(a), rows[2].dot(a), 0.0));
    Mat4::from_cols(x, y, z, glam::vec4(-rows[0].dot(mid), -rows[1].dot(mid), -rows[2].dot(mid), 1.0))
}

/// ผืนสำหรับแสงฟุ้งตามขนาดจอ
unsafe fn haze(gl: &glow::Context, size: (i32, i32)) -> Result<Bloom, String> {
    let sheet = |w: i32, h: i32, kind: u32| {
        // SAFETY: สร้าง texture ใน context นี้
        unsafe {
            let tex = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, Some(tex));
            gl.tex_storage_2d(glow::TEXTURE_2D, 1, kind, w, h);
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            Ok::<_, String>(tex)
        }
    };
    let half = |cut: i32| {
        let size = ((size.0 / cut).max(1), (size.1 / cut).max(1));
        let tex = sheet(size.0, size.1, glow::RGBA8)?;
        // SAFETY: ผูกผืนที่เพิ่งสร้างกับ framebuffer ใหม่
        unsafe {
            let frame = gl.create_framebuffer()?;
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
            gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::TEXTURE_2D, Some(tex), 0);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            Ok::<_, String>(Half { frame, tex, size })
        }
    };
    let pair = |cut| Ok::<_, String>([half(cut)?, half(cut)?]);
    // จอไม่มีช่องความโปร่ง สำเนาจึงต้องเป็น RGB
    Ok(Bloom { shot: sheet(size.0, size.1, glow::RGB8)?, steps: [pair(4)?, pair(8)?, pair(16)?], size })
}

unsafe fn hull_mesh(gl: &glow::Context) -> Result<Mesh, String> {
    let hull = ship::hull();
    // SAFETY: สร้าง buffer ใน context นี้ ข้อมูลเรียงตาม attribute ที่ประกาศ
    unsafe {
        let mut m = stream(gl, &[3, 3, 2], false)?;
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes(&hull.data), glow::STATIC_DRAW);
        gl.bind_vertex_array(None);
        m.count = (hull.data.len() / 8) as i32;
        Ok(m)
    }
}

unsafe fn shade_map(gl: &glow::Context, side: i32) -> Result<(glow::Framebuffer, glow::Texture), String> {
    // SAFETY: สร้าง object ใน context นี้
    unsafe {
        let (frame, tex) = (gl.create_framebuffer()?, gl.create_texture()?);
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_storage_2d(glow::TEXTURE_2D, 1, glow::DEPTH_COMPONENT24, side, side);
        for (k, v) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            (glow::TEXTURE_COMPARE_MODE, glow::COMPARE_REF_TO_TEXTURE),
            (glow::TEXTURE_COMPARE_FUNC, glow::LEQUAL),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(frame));
        gl.framebuffer_texture_2d(glow::FRAMEBUFFER, glow::DEPTH_ATTACHMENT, glow::TEXTURE_2D, Some(tex), 0);
        gl.draw_buffers(&[glow::NONE]);
        gl.read_buffer(glow::NONE);
        gl.bind_framebuffer(glow::FRAMEBUFFER, None);
        Ok((frame, tex))
    }
}

unsafe fn sphere_mesh(gl: &glow::Context) -> Result<Mesh, String> {
    const W: u16 = 320;
    const H: u16 = 200;
    let mut v = Vec::new();
    let mut idx: Vec<u8> = Vec::new();
    for j in 0..=H {
        for i in 0..=W {
            let lat = 90.0 - 180.0 * f32::from(j) / f32::from(H);
            v.extend(te_scenes::frame::lat_lon(lat, 360.0 * f32::from(i) / f32::from(W)).to_array());
        }
    }
    let mut count = 0;
    for j in 0..H {
        for i in 0..W {
            let a = j * (W + 1) + i;
            let b = a + W + 1;
            for k in [a, b, a + 1, a + 1, b, b + 1] {
                idx.extend(k.to_ne_bytes());
                count += 1;
            }
        }
    }
    // SAFETY: สร้าง buffer ใน context นี้ ดัชนีสูงสุดน้อยกว่าจำนวนจุดยอด
    unsafe {
        let mut m = stream(gl, &[3], false)?;
        upload(gl, &m, &v);
        let ib = gl.create_buffer()?;
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(ib));
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, &idx, glow::STATIC_DRAW);
        gl.bind_vertex_array(None);
        m.count = count;
        Ok(m)
    }
}
