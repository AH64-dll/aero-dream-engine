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
