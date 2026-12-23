//! ลวดลายสุ่ม 3 มิติที่ต่อกันไร้รอย ใช้กับก๊าซและฝุ่น คำนวณครั้งเดียวตอนเปิดเกม

use glow::HasContext;

const N: usize = 48;

fn hash(x: usize, y: usize, z: usize, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f)
        ^ seed.wrapping_mul(0x9e37_79b9);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    (h ^ (h >> 15)) as f32 / u32::MAX as f32
}

/// ค่าสุ่มเรียบที่วนซ้ำทุก `cells` ช่อง พิกัดอยู่ในช่วง 0–1
fn value(p: [f32; 3], cells: usize, seed: u32) -> f32 {
    let at = p.map(|v| v * cells as f32);
    let i = at.map(|v| v as usize);
    let f = at.map(|v| v.fract()).map(|v| v * v * (3.0 - 2.0 * v));
    let mut sum = 0.0;
    for c in 0..8 {
        let o = [c & 1, (c >> 1) & 1, c >> 2];
        let w: f32 = (0..3).map(|k| if o[k] == 1 { f[k] } else { 1.0 - f[k] }).product();
        sum += w * hash((i[0] + o[0]) % cells, (i[1] + o[1]) % cells, (i[2] + o[2]) % cells, seed);
    }
    sum
}

fn fbm(p: [f32; 3], first: usize, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut total) = (0.0, 1.0, 0.0);
    for k in 0..octaves {
        sum += amp * value(p, first << k, seed + k);
        total += amp;
        amp *= 0.52;
    }
    // ยืดให้เต็มช่วงมากขึ้น เพราะผลรวมของหลายชั้นกระจุกอยู่ใกล้ 0.5
    ((sum / total - 0.5) * 1.6 + 0.5).clamp(0.0, 1.0)
}

pub fn texture(gl: &glow::Context) -> Result<glow::Texture, String> {
    let mut data = Vec::with_capacity(N * N * N * 4);
    for z in 0..N {
        for y in 0..N {
            for x in 0..N {
                let p = [x, y, z].map(|v| v as f32 / N as f32);
                let v = [fbm(p, 4, 3, 1), fbm(p, 6, 3, 11), fbm(p, 3, 4, 23), fbm(p, 8, 2, 37)];
                data.extend(v.map(|v| (v * 255.0) as u8));
            }
        }
    }
    let n = N as i32;
    // SAFETY: สร้าง texture ใน context นี้ ข้อมูลยาว N³ × 4 ไบต์ตามที่ประกาศ
    unsafe {
        let t = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_3D, Some(t));
        let pixels = glow::PixelUnpackData::Slice(Some(&data));
        // tex_image_3d ของ glow 0.16 บนเว็บส่ง border กับ depth สลับกัน จึงจองที่ก่อนแล้วเติมข้อมูล
        gl.tex_storage_3d(glow::TEXTURE_3D, 1, glow::RGBA8, n, n, n);
        gl.tex_sub_image_3d(glow::TEXTURE_3D, 0, 0, 0, 0, n, n, n, glow::RGBA, glow::UNSIGNED_BYTE, pixels);
        for (k, v) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::REPEAT),
            (glow::TEXTURE_WRAP_T, glow::REPEAT),
            (glow::TEXTURE_WRAP_R, glow::REPEAT),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_3D, k, v as i32);
        }
        Ok(t)
    }
}
