use web_sys::{AudioContext, OscillatorType};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    Move,
    Rotate,
    Hold,
    HardDrop,
    LineClear,
    TSpin,
    Hit,
    Miss,
    OpenerComplete,
}

#[derive(Default)]
pub struct AudioEngine {
    ctx: Option<AudioContext>,
}

impl AudioEngine {
    pub fn new() -> Self {
        Self { ctx: None }
    }

    pub fn play(&mut self, sfx: Sfx, enabled: bool, volume: f64) {
        if !enabled || !volume.is_finite() || volume <= 0.0 {
            return;
        }

        if self.ctx.is_none() {
            let Ok(ctx) = AudioContext::new() else {
                return;
            };
            self.ctx = Some(ctx);
        }

        let Some(ctx) = self.ctx.as_ref() else {
            return;
        };

        let _ = ctx.resume();

        let vol = volume.clamp(0.0, 1.0) as f32;
        let peak = (0.15 * vol).max(0.0002);

        match sfx {
            Sfx::Move => {
                play_tone(ctx, OscillatorType::Triangle, 220.0, None, 0.0, 0.022, peak * 0.5);
            }
            Sfx::Rotate => {
                play_tone(ctx, OscillatorType::Sine, 360.0, Some(440.0), 0.0, 0.028, peak * 0.7);
            }
            Sfx::Hold => {
                play_tone(ctx, OscillatorType::Triangle, 300.0, Some(240.0), 0.0, 0.035, peak * 0.7);
            }
            Sfx::HardDrop => {
                play_tone(ctx, OscillatorType::Triangle, 180.0, Some(75.0), 0.0, 0.045, peak);
            }
            Sfx::Hit => {
                play_tone(ctx, OscillatorType::Sine, 587.33, None, 0.0, 0.050, peak * 0.85);
            }
            Sfx::Miss => {
                play_tone(ctx, OscillatorType::Sawtooth, 165.0, Some(110.0), 0.0, 0.075, peak * 0.8);
            }
            Sfx::LineClear => {
                play_tone(ctx, OscillatorType::Sine, 523.25, None, 0.0, 0.045, peak);
                play_tone(ctx, OscillatorType::Sine, 659.25, None, 0.035, 0.065, peak);
            }
            Sfx::TSpin => {
                play_tone(ctx, OscillatorType::Triangle, 587.33, None, 0.0, 0.045, peak);
                play_tone(ctx, OscillatorType::Sine, 880.0, None, 0.040, 0.075, peak);
            }
            Sfx::OpenerComplete => {
                play_tone(ctx, OscillatorType::Sine, 659.25, None, 0.0, 0.055, peak);
                play_tone(ctx, OscillatorType::Sine, 1046.50, None, 0.050, 0.090, peak);
            }
        }
    }
}

fn play_tone(
    ctx: &AudioContext,
    osc_type: OscillatorType,
    freq_start: f32,
    freq_end: Option<f32>,
    delay_s: f64,
    duration_s: f64,
    gain_peak: f32,
) {
    let Ok(osc) = ctx.create_oscillator() else {
        return;
    };
    let Ok(gain) = ctx.create_gain() else {
        return;
    };

    let now = ctx.current_time() + delay_s;
    let end = now + duration_s;

    osc.set_type(osc_type);
    let freq_param = osc.frequency();
    let _ = freq_param.set_value_at_time(freq_start, now);
    if let Some(f_end) = freq_end {
        let _ = freq_param.exponential_ramp_to_value_at_time(f_end.max(20.0), end);
    }

    let gain_param = gain.gain();
    let _ = gain_param.set_value_at_time(gain_peak.max(0.0002), now);
    let _ = gain_param.exponential_ramp_to_value_at_time(0.0001, end);

    if osc.connect_with_audio_node(&gain).is_err() {
        return;
    }
    if gain.connect_with_audio_node(&ctx.destination()).is_err() {
        return;
    }

    let _ = osc.start_with_when(now);
    let _ = osc.stop_with_when(end);
}
