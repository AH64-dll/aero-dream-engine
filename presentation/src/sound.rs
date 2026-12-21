//! Fixed-rate offline mixer; no DAC or physical audibility claims.
pub const RATE: u32 = 48000;
const SAMPLES_PER_TICK: usize = RATE as usize / 60;
fn cycle_phase(sample: usize) -> f32 {
    // These loops use 60 Hz harmonics, exactly one fundamental period per game tick.
    // Reduce in integer sample space before f32 conversion so different block splits are exact.
    std::f32::consts::TAU * (sample % SAMPLES_PER_TICK) as f32 / SAMPLES_PER_TICK as f32
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timbre {
    Impact,
    Warning,
    Deflect,
    Miss,
    Chime,
    Hum,
}
pub struct Cue<'a> {
    pub id: &'a str,
    pub tick: u64,
    pub timbre: Timbre,
    pub gain: f32,
    pub duration_ticks: u32,
}
pub struct Mix {
    pub pcm: Vec<i16>,
    pub markers: Vec<(String, u64)>,
    pub peak: i16,
}
pub fn mix(start: u64, ticks: u32, cues: &[Cue<'_>]) -> Result<Mix, String> {
    if ticks > 3600 {
        return Err("render at most 60 seconds per offline block".into());
    }
    let n = ticks as usize * 800;
    let mut sum = vec![0f32; n];
    let mut markers = vec![];
    let mut seen = std::collections::BTreeSet::new();
    for c in cues {
        if c.id.is_empty()
            || !seen.insert(c.id)
            || !(0.0..=1.).contains(&c.gain)
            || c.duration_ticks == 0
            || c.duration_ticks > 3600
        {
            return Err("invalid/duplicate cue".into());
        }
        let onset = (c.tick as i128 - start as i128) * 800;
        let duration = c.duration_ticks as i128 * 800;
        let lo = onset.max(0);
        let hi = (onset + duration).min(n as i128);
        if lo >= hi {
            continue;
        }
        if onset >= 0 {
            markers.push((c.id.into(), onset as u64))
        }
        for i in lo..hi {
            let t = (i - onset) as f32 / (RATE as f32);
            let u = (i - onset) as f32 / duration as f32;
            let (f, e) = match c.timbre {
                Timbre::Hum => (60., 1.),
                Timbre::Chime => (660., (-3. * u).exp()),
                Timbre::Warning => (
                    210. + 160. * u,
                    0.65 + 0.35 * (u * std::f32::consts::TAU * 2.).cos(),
                ),
                Timbre::Deflect => (970. - 75. * u, (-7. * u).exp()),
                Timbre::Miss => (300. - 115. * u, (u * std::f32::consts::PI).sin()),
                Timbre::Impact => (115. + 30. * (1. - u), (-5. * u).exp()),
            };
            let envelope = (t * 400.).min(1.) * ((1. - u) * 60.).min(1.) * e;
            sum[i as usize] += c.gain * envelope * (std::f32::consts::TAU * f * t).sin();
        }
    }
    let pcm: Vec<i16> = sum
        .into_iter()
        .map(|v| (v.clamp(-1., 1.) * 32767.).round() as i16)
        .collect();
    let peak = pcm.iter().map(|v| v.saturating_abs()).max().unwrap_or(0);
    Ok(Mix { pcm, markers, peak })
}
impl Mix {
    pub fn wav(&self) -> Vec<u8> {
        let n = (self.pcm.len() * 2) as u32;
        let mut b = b"RIFF".to_vec();
        b.extend((36 + n).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(RATE.to_le_bytes());
        b.extend((RATE * 2).to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend(n.to_le_bytes());
        for x in &self.pcm {
            b.extend(x.to_le_bytes());
        }
        b
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_samples_match_markers() {
        let m = mix(
            20,
            12,
            &[Cue {
                id: "t.hit",
                tick: 23,
                timbre: Timbre::Impact,
                gain: 0.5,
                duration_ticks: 4,
            }],
        )
        .unwrap();
        assert_eq!(m.markers, vec![("t.hit".into(), 2400)]);
        assert!(m.pcm[..2400].iter().all(|x| *x == 0));
        assert!(m.peak > 10000);
        assert!(m.pcm[5600..].iter().all(|x| *x == 0));
        assert_eq!(m.wav().len(), 44 + 9600 * 2);
        assert_eq!(mix(0, 2, &[]).unwrap().peak, 0);
    }
}

#[derive(Default)]
pub struct LiveMix {
    voices: Vec<(String, u64, Timbre, f32, u32)>,
}
impl LiveMix {
    pub fn new() -> Self {
        Self::default()
    }
    /// Clear all pending voices on retry, area transition, or reload so no cue repeats.
    pub fn clear(&mut self) {
        self.voices.clear();
    }
    pub fn emit(
        &mut self,
        id: &str,
        tick: u64,
        timbre: Timbre,
        gain: f32,
        duration_ticks: u32,
    ) -> Result<(), String> {
        if self.voices.len() >= 128
            || id.is_empty()
            || id.len() > 160
            || self.voices.iter().any(|v| v.0 == id)
            || !(0.0..=1.).contains(&gain)
            || !(1..=3600).contains(&duration_ticks)
        {
            return Err("K4 invalid, duplicate, or over-budget live audio cue".into());
        }
        self.voices
            .push((id.into(), tick, timbre, gain, duration_ticks));
        Ok(())
    }
    pub fn block(&mut self, start: u64, ticks: u32) -> Result<Mix, String> {
        let stop = start.checked_add(ticks as u64).ok_or("tick overflow")?;
        let cues: Vec<_> = self
            .voices
            .iter()
            .map(|v| Cue {
                id: &v.0,
                tick: v.1,
                timbre: v.2,
                gain: v.3,
                duration_ticks: v.4,
            })
            .collect();
        let m = mix(start, ticks, &cues)?;
        self.voices
            .retain(|v| v.1.saturating_add(v.4 as u64) > stop);
        Ok(m)
    }
}
#[cfg(test)]
mod continuous {
    use super::*;
    #[test]
    fn block_edges_match_single_buffer() {
        let mut l = LiveMix::new();
        l.emit("hit.3.0", 3, Timbre::Impact, 0.51, 8).unwrap();
        let a = l.block(0, 7).unwrap();
        let b = l.block(7, 10).unwrap();
        let all = mix(
            0,
            17,
            &[Cue {
                id: "hit.3.0",
                tick: 3,
                timbre: Timbre::Impact,
                gain: 0.51,
                duration_ticks: 8,
            }],
        )
        .unwrap();
        assert_eq!(a.pcm.into_iter().chain(b.pcm).collect::<Vec<_>>(), all.pcm);
    }
    #[test]
    fn six_db_loop_control() {
        let f = |g| {
            mix(
                0,
                20,
                &[Cue {
                    id: "tv",
                    tick: 0,
                    timbre: Timbre::Hum,
                    gain: g,
                    duration_ticks: 20,
                }],
            )
            .unwrap()
        };
        let rms = |m: Mix| {
            (m.pcm.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / m.pcm.len() as f64).sqrt()
        };
        let db = 20. * (rms(f(0.15)) / rms(f(0.30))).log10();
        assert!((db + 6.0206).abs() < 0.005);
    }
}

/// Continuous neighborhood CRT hum. Gain comes from the authoritative six-memory visibility
/// state and the bounded author's gain. Global sample phase is stable across block boundaries.
pub fn tv_loop(_tick: u64, ticks: u32, gain_millidb: Option<i32>) -> Result<Mix, String> {
    if ticks > 3600 || gain_millidb.is_some_and(|g| !(-96000..=0).contains(&g)) {
        return Err("K4 invalid TV mixer span/level".into());
    }
    let gain = gain_millidb.map_or(0., |db| 10f32.powf(db as f32 / 20000.)) * 0.72;
    let mut pcm = Vec::with_capacity(ticks as usize * 800);
    for sample in 0..ticks as usize * 800 {
        let phase = cycle_phase(sample);
        let s = (phase.sin() * 0.85 + (phase * 2.).sin() * 0.15) * gain;
        pcm.push((s * 32767.).round() as i16);
    }
    let peak = pcm
        .iter()
        .copied()
        .map(i16::saturating_abs)
        .max()
        .unwrap_or(0);
    Ok(Mix {
        pcm,
        markers: vec![],
        peak,
    })
}
impl Mix {
    pub fn add(&mut self, other: &Mix) -> Result<(), String> {
        if self.pcm.len() != other.pcm.len() {
            return Err("mismatched PCM span".into());
        }
        for (a, b) in self.pcm.iter_mut().zip(&other.pcm) {
            *a = a.saturating_add(*b)
        }
        self.peak = self
            .pcm
            .iter()
            .copied()
            .map(i16::saturating_abs)
            .max()
            .unwrap_or(0);
        self.markers.extend(other.markers.iter().cloned());
        Ok(())
    }
}
/// Original Deep End ambient water tone; uses a reduced upper partial under water.
/// Stable absolute phase across contiguous blocks; mono evidence, not head-tracked acoustics.
pub fn water_loop(tick: u64, ticks: u32, submerged: bool) -> Result<Mix, String> {
    let mut m = mix(tick, ticks, &[])?;
    let hi = if submerged { 0.007 } else { 0.040 };
    for (i, s) in m.pcm.iter_mut().enumerate() {
        let phase = cycle_phase(i);
        *s = ((0.055 * (phase * 2.).sin() + hi * (phase * 16.).sin()) * 32767.).round() as i16;
    }
    m.peak = m.pcm.iter().map(|s| s.saturating_abs()).max().unwrap_or(0);
    Ok(m)
}

#[cfg(test)]
mod partitions {
    use super::*;
    #[test]
    fn ambience_sample_bytes_ignore_block_partition() {
        type Loop = fn(u64, u32) -> Result<Mix, String>;
        let tones: [Loop; 3] = [
            |start, len| tv_loop(start, len, Some(-12000)),
            |start, len| water_loop(start, len, false),
            |start, len| water_loop(start, len, true),
        ];
        for f in tones {
            let full = f(58, 130).unwrap().pcm;
            let mut split = Vec::new();
            let mut tick = 58;
            for len in [1, 2, 37, 59, 31] {
                split.extend(f(tick, len).unwrap().pcm);
                tick += u64::from(len);
            }
            assert_eq!(full, split);
            assert!(full.iter().any(|&x| x != 0));
        }
        assert!(tv_loop(58, 130, None).unwrap().pcm.iter().all(|&x| x == 0));
    }
}

impl Mix {
    /// Integer gain keeps muted and split audio blocks reproducible.
    pub fn volume(mut self, percent: u8) -> Self {
        if percent >= 100 {
            return self;
        }
        self.peak = 0;
        for sample in &mut self.pcm {
            *sample = (i32::from(*sample) * i32::from(percent) / 100) as i16;
            self.peak = self.peak.max(sample.saturating_abs());
        }
        self
    }
}
#[test]
fn silent_mix_retains_markers() {
    let input = Mix {
        pcm: vec![32767, -32768, 0],
        peak: 32767,
        markers: vec![("hit".into(), 10)],
    };
    let block = input.volume(0);
    assert_eq!(block.pcm, vec![0, 0, 0]);
    assert_eq!(block.peak, 0);
    assert_eq!(block.markers.len(), 1);
}

#[test]
fn combat_audio_is_distinct_and_independent_of_block_size() {
    let mut waves = Vec::new();
    for timbre in [
        Timbre::Warning,
        Timbre::Miss,
        Timbre::Deflect,
        Timbre::Impact,
    ] {
        let mut live = LiveMix::new();
        live.emit("tick-602.0", 602, timbre, 0.15, 20).unwrap();
        let mut samples = Vec::new();
        let mut markers = Vec::new();
        for tick in 600..624 {
            let block = live.block(tick, 1).unwrap();
            markers.extend(block.markers);
            samples.extend(block.pcm);
        }
        let reference = mix(
            600,
            24,
            &[Cue {
                id: "tick-602.0",
                tick: 602,
                timbre,
                gain: 0.15,
                duration_ticks: 20,
            }],
        )
        .unwrap();
        assert_eq!(samples, reference.pcm);
        assert_eq!(markers.len(), 1);
        assert!(reference.peak > 1000 && reference.peak < 6000);
        assert!(!waves.contains(&samples));
        waves.push(samples);
        assert_eq!(reference.volume(0).peak, 0);
    }
}

/// Compute azimuth in radians from player facing (0=-Z, 1=+X, 2=+Z, 3=-X) toward an object.
pub fn azimuth_from_facing(facing: u8, px_mm: i32, pz_mm: i32, ox_mm: i32, oz_mm: i32) -> f32 {
    let dx = (ox_mm - px_mm) as f32;
    let dz = (oz_mm - pz_mm) as f32;
    let (fx, fz, rx, rz) = match facing % 4 {
        0 => (0., -1., 1., 0.),
        1 => (1., 0., 0., 1.),
        2 => (0., 1., -1., 0.),
        _ => (-1., 0., 0., -1.),
    };
    let forward = dx * fx + dz * fz;
    let right = dx * rx + dz * rz;
    right.atan2(forward.max(1e-3))
}

/// Constant-power mono-to-stereo panner. Zero clipping guaranteed across [-PI, PI].
pub fn pan_mono_to_stereo(mono: &[i16], azimuth_rad: f32) -> Vec<[i16; 2]> {
    let pan = azimuth_rad.sin().clamp(-1., 1.);
    let angle = (pan + 1.) * 0.25 * std::f32::consts::PI;
    let (lg, rg) = (angle.cos(), angle.sin());
    mono.iter()
        .map(|&s| {
            let v = s as f32;
            [
                (v * lg).clamp(-32767., 32767.).round() as i16,
                (v * rg).clamp(-32767., 32767.).round() as i16,
            ]
        })
        .collect()
}

fn peak_of(pcm: &[i16]) -> i16 {
    pcm.iter()
        .copied()
        .map(i16::saturating_abs)
        .max()
        .unwrap_or(0)
}

/// Subtle Dream Lab desk resonance loop (ambience bus). Exact across block splits.
pub fn dream_lab_loop(_tick: u64, ticks: u32, scattered: bool) -> Result<Mix, String> {
    if ticks > 3600 {
        return Err("render at most 60 seconds per offline block".into());
    }
    let total = ticks as usize * SAMPLES_PER_TICK;
    let mut pcm = Vec::with_capacity(total);
    let upper = if scattered { 0.032 } else { 0.011 };
    let base_sample = 0usize;
    for i in 0..total {
        let phase = cycle_phase(base_sample + i);
        let v = 0.035 * (phase * 1.0).sin() + upper * (phase * 5.0).sin();
        pcm.push((v * 32767.).round() as i16);
    }
    let peak = peak_of(&pcm);
    Ok(Mix {
        pcm,
        markers: vec![],
        peak,
    })
}

/// Gentle Lullaby music-box loop (music bus). Shifts timbre when heart opens. Exact across splits.
pub fn lullaby_music_loop(_tick: u64, ticks: u32, verse: u8, open: bool) -> Result<Mix, String> {
    if ticks > 3600 {
        return Err("render at most 60 seconds per offline block".into());
    }
    let total = ticks as usize * SAMPLES_PER_TICK;
    let mut pcm = Vec::with_capacity(total);
    let mult = match verse {
        0 | 1 => 6.0,
        2 => 7.0,
        _ => 8.0,
    };
    let open_amp = if open { 0.030 } else { 0.010 };
    let start_sample = 0usize;
    for i in 0..total {
        let p = cycle_phase(start_sample + i);
        let v = 0.030 * (p * mult).sin() + open_amp * (p * (mult + 3.0)).sin();
        pcm.push((v * 32767.).round() as i16);
    }
    let peak = peak_of(&pcm);
    Ok(Mix {
        pcm,
        markers: vec![],
        peak,
    })
}

/// Soft rhythmic Arcade synth loop (music bus). Exact across block splits.
pub fn arcade_loop(_tick: u64, ticks: u32, progress: u8) -> Result<Mix, String> {
    if ticks > 3600 {
        return Err("render at most 60 seconds per offline block".into());
    }
    let total = ticks as usize * SAMPLES_PER_TICK;
    let mut pcm = Vec::with_capacity(total);
    let harmonic = 4.0 + f32::from(progress.min(3)) * 2.0;
    let start_sample = 0usize;
    for i in 0..total {
        let p = cycle_phase(start_sample + i);
        let v = 0.028 * (p * 3.0).sin() + 0.018 * (p * harmonic).sin();
        pcm.push((v * 32767.).round() as i16);
    }
    let peak = peak_of(&pcm);
    Ok(Mix {
        pcm,
        markers: vec![],
        peak,
    })
}

/// Soft high-altitude Broken Sky breeze loop (ambience bus). Exact across block splits.
pub fn broken_sky_loop(_tick: u64, ticks: u32) -> Result<Mix, String> {
    if ticks > 3600 {
        return Err("render at most 60 seconds per offline block".into());
    }
    let total = ticks as usize * SAMPLES_PER_TICK;
    let mut pcm = Vec::with_capacity(total);
    let start_sample = 0usize;
    for i in 0..total {
        let p = cycle_phase(start_sample + i);
        let v = 0.024 * (p * 2.0).sin() + 0.010 * (p * 9.0).sin();
        pcm.push((v * 32767.).round() as i16);
    }
    let peak = peak_of(&pcm);
    Ok(Mix {
        pcm,
        markers: vec![],
        peak,
    })
}

/// Smooth 30-tick (0.5 s) crossfader between room ambience blocks. Exact zero when muted.
#[derive(Default)]
pub struct AmbienceCrossfader {
    prev_area: Option<String>,
    fade_left: u16,
    last_pcm: Vec<i16>,
}
impl AmbienceCrossfader {
    pub const FADE_TICKS: u16 = 30;
    pub fn reset(&mut self) {
        self.prev_area = None;
        self.fade_left = 0;
        self.last_pcm.clear();
    }
    pub fn apply(&mut self, area: &str, mut next: Mix) -> Mix {
        let changed = self.prev_area.as_deref().is_some_and(|prev| prev != area);
        if changed {
            self.fade_left = Self::FADE_TICKS;
        }
        self.prev_area = Some(area.into());
        if self.fade_left > 0 && self.last_pcm.len() == next.pcm.len() {
            let fade_in = i32::from(Self::FADE_TICKS - self.fade_left + 1);
            let fade_out = i32::from(self.fade_left);
            let denom = i32::from(Self::FADE_TICKS);
            for (dst, &old) in next.pcm.iter_mut().zip(&self.last_pcm) {
                let blended = (i32::from(old) * fade_out + i32::from(*dst) * fade_in) / denom;
                *dst = blended.clamp(-32767, 32767) as i16;
            }
            next.peak = peak_of(&next.pcm);
            self.fade_left -= 1;
        }
        self.last_pcm.clone_from(&next.pcm);
        next
    }
}

#[cfg(test)]
mod stage2_audio {
    use super::*;
    #[test]
    fn new_room_loops_are_block_split_invariant_and_unclipped() {
        type F = fn(u64, u32) -> Result<Mix, String>;
        let loops: [F; 6] = [
            |t, n| dream_lab_loop(t, n, false),
            |t, n| dream_lab_loop(t, n, true),
            |t, n| lullaby_music_loop(t, n, 1, false),
            |t, n| lullaby_music_loop(t, n, 2, true),
            |t, n| arcade_loop(t, n, 2),
            broken_sky_loop,
        ];
        for f in loops {
            let whole = f(17, 12).unwrap();
            assert!(whole.peak > 0 && whole.peak < i16::MAX);
            let mut split = Vec::new();
            let mut cur = 17;
            for len in [1, 3, 2, 6] {
                split.extend(f(cur, len).unwrap().pcm);
                cur += u64::from(len);
            }
            assert_eq!(whole.pcm, split);
            assert_eq!(whole.volume(0).peak, 0);
        }
    }

    #[test]
    fn spatial_pan_crossfade_and_clear_prevent_repeats() {
        let mono = vec![1000i16; 16];
        let left = pan_mono_to_stereo(&mono, -std::f32::consts::FRAC_PI_2);
        let right = pan_mono_to_stereo(&mono, std::f32::consts::FRAC_PI_2);
        assert!(left[0][0] > left[0][1] && right[0][1] > right[0][0]);
        assert!(
            (azimuth_from_facing(0, 0, 0, 1000, -1000) - std::f32::consts::FRAC_PI_4).abs() < 0.01
        );

        let mut xf = AmbienceCrossfader::default();
        let a = Mix {
            pcm: vec![1000; 8],
            markers: vec![],
            peak: 1000,
        };
        let b = Mix {
            pcm: vec![0; 8],
            markers: vec![],
            peak: 0,
        };
        assert_eq!(xf.apply("deep-end", a).pcm[0], 1000);
        let faded = xf.apply("dream-lab", b);
        assert!(faded.pcm[0] > 0 && faded.pcm[0] <= 1000);

        let mut live = LiveMix::new();
        live.emit("hit.1", 10, Timbre::Impact, 0.2, 8).unwrap();
        live.clear();
        assert_eq!(live.block(10, 8).unwrap().peak, 0);
    }
}
