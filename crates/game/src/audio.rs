//! เสียงในห้องนักบิน สังเคราะห์สดทั้งหมด อวกาศข้างนอกไม่มีเสียง

use web_sys::{AudioContext, AudioNode, BiquadFilterType, GainNode, OscillatorNode, OscillatorType};

pub struct Audio {
    ctx: AudioContext,
    master: GainNode,
    hum: GainNode,
    pitch: OscillatorNode,
    wind: GainNode,
    alarm_at: f64,
    volume: f32,
}

fn link(a: &AudioNode, b: &AudioNode) {
    let _ = a.connect_with_audio_node(b);
}

impl Audio {
    /// ต้องเรียกหลังผู้เล่นคลิกหรือกดปุ่มแล้ว เบราว์เซอร์จึงยอมให้มีเสียง
    pub fn new(volume: f32) -> Option<Self> {
        let ctx = AudioContext::new().ok()?;
        let gain = |v: f32| {
            let g = ctx.create_gain().ok()?;
            g.gain().set_value(v);
            Some(g)
        };
        let (master, hum, wind) = (gain(volume)?, gain(0.0)?, gain(0.0)?);
        link(&master, &ctx.destination());

        let low = ctx.create_biquad_filter().ok()?;
        low.set_type(BiquadFilterType::Lowpass);
        low.frequency().set_value(170.0);
        link(&low, &hum);
        link(&hum, &master);
        let osc = |hz: f32| {
            let o = ctx.create_oscillator().ok()?;
            o.set_type(OscillatorType::Sawtooth);
            o.frequency().set_value(hz);
            link(&o, &low);
            let _ = o.start();
            Some(o)
        };
        let pitch = osc(46.0)?;
        osc(46.7)?;

        // เสียงซ่าวนซ้ำสองวินาทีสำหรับระบบระบายอากาศและไอเครื่องยนต์
        let rate = ctx.sample_rate();
        let n = (rate * 2.0) as usize;
        let mut r = te_scenes::cloud::Rng::new(12);
        let data: Vec<f32> = (0..n).map(|_| r.f() * 2.0 - 1.0).collect();
        let buffer = ctx.create_buffer(1, n as u32, rate).ok()?;
        buffer.copy_to_channel(&data, 0).ok()?;
        let src = ctx.create_buffer_source().ok()?;
        src.set_buffer(Some(&buffer));
        src.set_loop(true);
        let band = ctx.create_biquad_filter().ok()?;
        band.set_type(BiquadFilterType::Bandpass);
        band.frequency().set_value(420.0);
        band.q().set_value(0.6);
        link(&src, &band);
        link(&band, &wind);
        link(&wind, &master);
        let _ = src.start();
        Some(Self { ctx, master, hum, pitch, wind, alarm_at: 0.0, volume })
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v;
        let _ = self.master.gain().set_target_at_time(v, self.ctx.current_time(), 0.05);
    }

    pub fn wake(&self) {
        let _ = self.ctx.resume();
    }

    pub fn sleep(&self) {
        let _ = self.ctx.suspend();
    }

    /// ปรับเสียงเครื่องยนต์ `power` 0–1 `warp` 0–1
    pub fn update(&mut self, power: f32, warp: f32, alarm: bool, quiet: bool) {
        let t = self.ctx.current_time();
        let k = if quiet { 0.0 } else { 1.0 };
        let _ = self.hum.gain().set_target_at_time(k * (0.05 + 0.3 * power + 0.35 * warp), t, 0.12);
        let _ = self.wind.gain().set_target_at_time(k * (0.012 + 0.07 * power + 0.2 * warp), t, 0.12);
        let _ = self.pitch.frequency().set_target_at_time(46.0 + 22.0 * power + 90.0 * warp, t, 0.2);
        if alarm && !quiet && t > self.alarm_at {
            self.alarm_at = t + 0.62;
            self.tone(740.0, 0.0, 0.16, 0.13, OscillatorType::Square);
            self.tone(560.0, 0.2, 0.16, 0.13, OscillatorType::Square);
        }
    }

    fn tone(&self, hz: f32, delay: f64, len: f64, vol: f32, kind: OscillatorType) {
        let (Ok(o), Ok(g)) = (self.ctx.create_oscillator(), self.ctx.create_gain()) else { return };
        let t = self.ctx.current_time() + delay;
        o.set_type(kind);
        o.frequency().set_value(hz);
        let p = g.gain();
        let _ = p.set_value_at_time(0.0001, t);
        let _ = p.linear_ramp_to_value_at_time(vol, t + 0.012);
        let _ = p.exponential_ramp_to_value_at_time(0.0001, t + len);
        link(&o, &g);
        link(&g, &self.master);
        let _ = o.start_with_when(t);
        let _ = o.stop_with_when(t + len + 0.05);
    }

    pub fn click(&self) {
        self.tone(1150.0, 0.0, 0.06, 0.09, OscillatorType::Sine);
    }

    pub fn ping(&self, k: f32) {
        self.tone(620.0 + 520.0 * k, 0.0, 0.09, 0.08, OscillatorType::Sine);
    }

    pub fn found(&self) {
        for (i, hz) in [523.3, 659.3, 784.0].into_iter().enumerate() {
            self.tone(hz, i as f64 * 0.11, 0.7, 0.12, OscillatorType::Triangle);
        }
    }

    pub fn mission(&self) {
        for (i, hz) in [392.0, 523.3, 659.3, 1046.5].into_iter().enumerate() {
            self.tone(hz, i as f64 * 0.14, 1.1, 0.12, OscillatorType::Triangle);
        }
    }

    pub fn lost(&self) {
        for (i, hz) in [220.0, 164.8, 110.0].into_iter().enumerate() {
            self.tone(hz, i as f64 * 0.18, 0.9, 0.16, OscillatorType::Sawtooth);
        }
    }
}
