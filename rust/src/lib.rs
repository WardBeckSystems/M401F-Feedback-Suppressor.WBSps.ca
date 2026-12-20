// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M401F, a feedback suppressor (the M401 Noise Suppressor family; this repository's DSP (Digital Signal Processing), wrapped as an insert by Ward-Beck-Plugin-Core; DSP Modules Audit 2026-12-13, 2026|59, item 1.5,
//! XTM.WBSps.ca#120; user, 2026-12-13: "use WBS catalogue model numbers"). A venue PA (Public Address), a press room, a studio
//! audience, a talkback loudspeaker or a presenter's wedge rings: the M401F finds each howl and drops a narrow notch
//! on it.
//!
//! Detection: what leaves the module (its channels mixed) in 4096-point frames, every 2048 samples, through an FFT (Fast Fourier Transform)
//! planned once (rustfft). A spectral peak that stands SENS (6 … 24 decibels, 12) over its neighbours (4 … 16 bins
//! either side), above −70 decibels relative to full scale, is followed frame to frame; one that GROWS (0.5 decibels or more each frame, three frames
//! in a row, four frames in all) is a howl. A steady tone (music) does not grow, and the onset of a tone into a frame
//! grows for at most two frames at this overlap, so neither is notched.
//!
//! Notches: twelve, all channels alike (linked). Eight dynamic, placed as howls are found, each released after 30 seconds
//! with no howl at it (the oldest gives way when all eight are in use); four static, placed while SETUP is held (sound
//! check) and kept with the settings (`fixed`). Each is a peaking biquad (RBJ (Robert Bristow-Johnson) audio equaliser cookbook, direct form I, as the M466S hum
//! notches) DEPTH (6 … 18 decibels, 12) down, WIDTH 1/10 … 1/80 octave (1/20). A howl that comes back inside a notch
//! deepens it 3 decibels, to 18. CLEAR forgets the dynamic notches (with SETUP held: the static ones too).
//! Not late: the notches are IIR (Infinite Impulse Response) and the detector listens beside the audio. IN out: straight through.

use rustfft::{num_complex::Complex, FftPlanner};
use serde_json::{json, Map, Value};
use std::sync::Arc;

/// An FFT of one size, planned once (the M466S's and AEC-1's, Ward-Beck-Plugin-Core inserts/src/m466 seconds.rs): forward on
/// split real / imaginary buffers, in place, through a buffer and scratch of its own, so running it allocates nothing.
struct Fft {
    forward: Arc<dyn rustfft::Fft<f32>>,
    buffer: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
}

impl Fft {
    fn new(size: usize) -> Fft {
        let forward = FftPlanner::new().plan_fft_forward(size);
        let scratch = vec![Complex::default(); forward.get_inplace_scratch_len()];
        Fft { forward, buffer: vec![Complex::default(); size], scratch }
    }

    /// Why: the detector's spectrum of one frame, in place on `real` / `imaginary`.
    fn run(&mut self, real: &mut [f32], imaginary: &mut [f32], _inverse: bool) {
        for ((bin, &real_part), &imaginary_part) in self.buffer.iter_mut().zip(real.iter()).zip(imaginary.iter()) {
            *bin = Complex::new(real_part, imaginary_part);
        }
        self.forward.process_with_scratch(&mut self.buffer, &mut self.scratch);
        for ((bin, real_part), imaginary_part) in self.buffer.iter().zip(real.iter_mut()).zip(imaginary.iter_mut()) {
            *real_part = bin.re;
            *imaginary_part = bin.im;
        }
    }
}

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(key: &str, value: &Value) -> Result<bool, String> {
    value.as_bool().ok_or_else(|| format!("{key} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn number(key: &str, value: &Value, lowest: f32, highest: f32) -> Result<f32, String> {
    let number = value.as_f64().ok_or_else(|| format!("{key} must be a number"))? as f32;
    if !(lowest..=highest).contains(&number) {
        return Err(format!("{key} {number} is outside {lowest} … {highest}"));
    }
    Ok(number)
}

const WINDOW_LENGTH: usize = 4096;
const HOP: usize = 2048;
const BINS: usize = WINDOW_LENGTH / 2 + 1;
const NOTCHES: usize = 12;
const DYNAMIC: usize = 8;
const RELEASE_SECONDS: f32 = 30.0;
const MAXIMUM_DEPTH: f32 = 18.0;
/// a peak under this (decibels relative to full scale) is not a howl yet
const FLOOR_DECIBELS: f32 = -70.0;
/// each frame's rise of a howl, and how many in a row
const RISE_DECIBELS: f32 = 0.5;
const RISES: u32 = 3;
const TRACKS: usize = 8;
/// the neighbours of a peak: bins `NEAREST_NEIGHBOUR` … `FARTHEST_NEIGHBOUR` away on either side (past the window's main lobe)
const NEAREST_NEIGHBOUR: usize = 4;
const FARTHEST_NEIGHBOUR: usize = 16;

/// A peaking biquad's coefficients (RBJ), normalised.
#[derive(Clone, Copy, Default)]
struct Coefficients {
    feedforward: [f32; 3],
    feedback: [f32; 2],
}

impl Coefficients {
    /// Why: one notch, `depth` decibels down at `frequency`, `octaves` octaves wide (the RBJ peaking form, so the depth is limited).
    fn notch(frequency: f32, depth: f32, octaves: f32, rate: f32) -> Coefficients {
        if frequency <= 0.0 || frequency >= rate * 0.45 {
            return Coefficients { feedforward: [1.0, 0.0, 0.0], feedback: [0.0, 0.0] };
        }
        let amplitude = 10f32.powf(-depth / 40.0);
        let angular_frequency = std::f32::consts::TAU * frequency / rate;
        let alpha = angular_frequency.sin() * (std::f32::consts::LN_2 / 2.0 * octaves * angular_frequency / angular_frequency.sin()).sinh();
        let normaliser = 1.0 + alpha / amplitude;
        Coefficients { feedforward: [(1.0 + alpha * amplitude) / normaliser, -2.0 * angular_frequency.cos() / normaliser, (1.0 - alpha * amplitude) / normaliser], feedback: [-2.0 * angular_frequency.cos() / normaliser, (1.0 - alpha / amplitude) / normaliser] }
    }
}

#[derive(Clone, Copy, Default)]
struct Notch {
    on: bool,
    fixed: bool,
    frequency: f32,
    depth: f32,
    /// seconds with no howl at it (a dynamic notch goes at RELEASE_S)
    quiet: f32,
    /// when it was placed (analysis frames), for "the oldest gives way"
    born: u64,
    coefficients: Coefficients,
}

/// A peak followed from frame to frame.
#[derive(Clone, Copy, Default)]
struct Track {
    bin: f32,
    level_decibels: f32,
    frames: u32,
    rises: u32,
}

/// The M401F Feedback Suppressor: one instance for each flow, with its settings, its twelve notches and its detector.
pub struct M401F {
    insert: bool,
    setup: bool,
    depth: f32,
    /// WIDTH as n of 1/n octave
    width: f32,
    sensitivity: f32,
    rate: u32,
    window: Vec<f32>,
    ring: Vec<f32>,
    position: usize,
    fill: usize,
    real: Vec<f32>,
    imaginary: Vec<f32>,
    spectrum_decibels: Vec<f32>,
    fft: Fft,
    notches: [Notch; NOTCHES],
    /// each channel's filter memory, per notch: x1 x2 y1 y2
    filter_state: Vec<[[f32; 4]; NOTCHES]>,
    tracks: [Track; TRACKS],
    candidates: [(f32, f32); TRACKS],
    frame: u64,
    /// seconds since the last howl was caught (the HOWL lamp), and where it was (the screen)
    since: f32,
    last_frequency: f32,
}

impl M401F {
    /// Makes a suppressor, IN lit, with the defaults: DEPTH 12 decibels, WIDTH 1/20 octave, SENS 12 decibels, no notch.
    pub fn new() -> M401F {
        let window = (0..WINDOW_LENGTH).map(|sample_index| 0.5 - 0.5 * (std::f32::consts::TAU * sample_index as f32 / WINDOW_LENGTH as f32).cos()).collect();
        M401F {
            insert: true, setup: false, depth: 12.0, width: 20.0, sensitivity: 12.0, rate: 0, window, ring: vec![0.0; WINDOW_LENGTH], position: 0, fill: 0,
            real: vec![0.0; WINDOW_LENGTH], imaginary: vec![0.0; WINDOW_LENGTH], spectrum_decibels: vec![-200.0; BINS], fft: Fft::new(WINDOW_LENGTH), notches: [Notch::default(); NOTCHES],
            filter_state: Vec::new(), tracks: [Track::default(); TRACKS], candidates: [(0.0, 0.0); TRACKS], frame: 0, since: 1e9, last_frequency: 0.0,
        }
    }

    /// Why: a change of WIDTH or rate re-shapes every notch.
    fn recoef(&mut self) {
        let (octaves, rate) = (1.0 / self.width, self.rate.max(1) as f32);
        for notch in self.notches.iter_mut().filter(|candidate| candidate.on) {
            notch.coefficients = Coefficients::notch(notch.frequency, notch.depth, octaves, rate);
        }
    }

    /// Why: a howl at `frequency` was caught: deepen the notch it is in, or place a new one (static in SETUP while one is free).
    fn catch(&mut self, frequency: f32) {
        self.since = 0.0;
        self.last_frequency = frequency;
        let half = frequency * (2f32.powf(0.5 / self.width) - 1.0);
        if let Some(notch) = self.notches.iter_mut().filter(|candidate| candidate.on && (candidate.frequency - frequency).abs() <= half).min_by(|first, second| (first.frequency - frequency).abs().total_cmp(&(second.frequency - frequency).abs())) {
            notch.quiet = 0.0;
            if notch.depth < MAXIMUM_DEPTH {
                notch.depth = (notch.depth + 3.0).min(MAXIMUM_DEPTH);
            } else {
                notch.frequency = 0.5 * (notch.frequency + frequency);
            }
            notch.coefficients = Coefficients::notch(notch.frequency, notch.depth, 1.0 / self.width, self.rate as f32);
            return;
        }
        let range = if self.setup && self.notches[DYNAMIC..].iter().any(|notch| !notch.on) { DYNAMIC..NOTCHES } else { 0..DYNAMIC };
        let slot = range.clone().find(|&slot_index| !self.notches[slot_index].on).unwrap_or_else(|| range.min_by_key(|&slot_index| self.notches[slot_index].born).unwrap());
        self.notches[slot] = Notch { on: true, fixed: slot >= DYNAMIC, frequency, depth: self.depth, quiet: 0.0, born: self.frame, coefficients: Coefficients::notch(frequency, self.depth, 1.0 / self.width, self.rate as f32) };
        for channel_state in self.filter_state.iter_mut() {
            channel_state[slot] = [0.0; 4];
        }
    }

    /// Why: one frame of what leaves the module: find the peaks, follow them, catch the ones that grow.
    fn analyse(&mut self) {
        self.frame += 1;
        let hop_seconds = HOP as f32 / self.rate as f32;
        self.since += hop_seconds;
        for notch in self.notches[..DYNAMIC].iter_mut().filter(|candidate| candidate.on) {
            notch.quiet += hop_seconds;
            if notch.quiet >= RELEASE_SECONDS {
                notch.on = false;
            }
        }
        for sample_index in 0..WINDOW_LENGTH {
            self.real[sample_index] = self.ring[(self.position + sample_index) % WINDOW_LENGTH] * self.window[sample_index];
            self.imaginary[sample_index] = 0.0;
        }
        self.fft.run(&mut self.real, &mut self.imaginary, false);
        // decibels relative to full scale of a sine: |spectrum| = amplitude · `WINDOW_LENGTH` / 4 under the Hann window
        let normaliser = 4.0 / WINDOW_LENGTH as f32;
        for bin in 0..BINS {
            let power = (self.real[bin] * self.real[bin] + self.imaginary[bin] * self.imaginary[bin]) * normaliser * normaliser;
            self.spectrum_decibels[bin] = 10.0 * (power + 1e-20).log10();
        }
        // the peaks that stand out, strongest first
        let mut candidate_count = 0;
        let lowest_bin = ((60.0 * WINDOW_LENGTH as f32 / self.rate as f32) as usize).max(FARTHEST_NEIGHBOUR + 1);
        let highest_bin = ((0.45 * WINDOW_LENGTH as f32) as usize).min(BINS - FARTHEST_NEIGHBOUR - 1);
        for bin in lowest_bin..highest_bin {
            let level = self.spectrum_decibels[bin];
            if level < FLOOR_DECIBELS || level < self.spectrum_decibels[bin - 1] || level < self.spectrum_decibels[bin + 1] || level <= self.spectrum_decibels[bin - 2] || level <= self.spectrum_decibels[bin + 2] {
                continue;
            }
            let mut neighbour_power = 0.0;
            for distance in NEAREST_NEIGHBOUR..=FARTHEST_NEIGHBOUR {
                neighbour_power += 10f32.powf(self.spectrum_decibels[bin - distance] / 10.0) + 10f32.powf(self.spectrum_decibels[bin + distance] / 10.0);
            }
            let neighbour_level = 10.0 * (neighbour_power / (2 * (FARTHEST_NEIGHBOUR - NEAREST_NEIGHBOUR + 1)) as f32 + 1e-20).log10();
            if level - neighbour_level < self.sensitivity {
                continue;
            }
            let (below, above) = (self.spectrum_decibels[bin - 1], self.spectrum_decibels[bin + 1]);
            let denominator = below - 2.0 * level + above;
            let offset = if denominator.abs() > 1e-9 { (0.5 * (below - above) / denominator).clamp(-0.5, 0.5) } else { 0.0 };
            let peak = (bin as f32 + offset, level - 0.25 * (below - above) * offset);
            if candidate_count < TRACKS {
                self.candidates[candidate_count] = peak;
                candidate_count += 1;
            } else if let Some(weakest) = (0..TRACKS).min_by(|&first, &second| self.candidates[first].1.total_cmp(&self.candidates[second].1)) {
                if self.candidates[weakest].1 < peak.1 {
                    self.candidates[weakest] = peak;
                }
            }
        }
        // follow: each track takes the candidate nearest it (within 1.5 bins), or ends
        let mut used = [false; TRACKS];
        let mut caught = [0f32; TRACKS];
        let mut caught_count = 0;
        for track in self.tracks.iter_mut().filter(|candidate| candidate.frames > 0) {
            let near = (0..candidate_count).filter(|&candidate_index| !used[candidate_index] && (self.candidates[candidate_index].0 - track.bin).abs() <= 1.5).min_by(|&first, &second| (self.candidates[first].0 - track.bin).abs().total_cmp(&(self.candidates[second].0 - track.bin).abs()));
            match near {
                Some(candidate_index) => {
                    used[candidate_index] = true;
                    let (bin, level) = self.candidates[candidate_index];
                    track.rises = if level >= track.level_decibels + RISE_DECIBELS { track.rises + 1 } else { 0 };
                    track.frames += 1;
                    track.bin = bin;
                    track.level_decibels = level;
                    if track.rises >= RISES && track.frames > RISES {
                        caught[caught_count] = bin;
                        caught_count += 1;
                        *track = Track::default();
                    }
                }
                None => *track = Track::default(),
            }
        }
        for candidate_index in (0..candidate_count).filter(|&index| !used[index]) {
            if let Some(track) = self.tracks.iter_mut().find(|candidate| candidate.frames == 0) {
                *track = Track { bin: self.candidates[candidate_index].0, level_decibels: self.candidates[candidate_index].1, frames: 1, rises: 0 };
            }
        }
        for &bin in &caught[..caught_count] {
            self.catch(bin * self.rate as f32 / WINDOW_LENGTH as f32);
        }
    }

    fn size(&mut self, rate: u32, channel_count: usize) {
        if rate != self.rate {
            self.rate = rate;
            self.recoef();
        }
        if self.filter_state.len() != channel_count {
            self.filter_state = vec![[[0.0; 4]; NOTCHES]; channel_count];
        }
    }
}

impl Default for M401F {
    fn default() -> Self {
        M401F::new()
    }
}

/// The insert's face (the shape of Ward-Beck-Plugin-Core's `Dsp` trait, which wraps it: inserts/src/repo_modules.rs).
impl M401F {
    /// Processes one block in place: `channels` is one slice a channel (planar); the same notches go on every channel. Adds no delay.
    pub fn process(&mut self, sample_rate: u32, channels: &mut [&mut [f32]]) {
        if sample_rate == 0 || channels.is_empty() {
            return;
        }
        if sample_rate != self.rate || self.filter_state.len() != channels.len() {
            self.size(sample_rate, channels.len());
        }
        if !self.insert {
            return;
        }
        for (channel, channel_state) in channels.iter_mut().zip(self.filter_state.iter_mut()) {
            for (notch, state) in self.notches.iter().zip(channel_state.iter_mut()).filter(|(candidate, _)| candidate.on) {
                let coefficients = notch.coefficients;
                for sample in channel.iter_mut() {
                    let output = coefficients.feedforward[0] * *sample + coefficients.feedforward[1] * state[0] + coefficients.feedforward[2] * state[1] - coefficients.feedback[0] * state[2] - coefficients.feedback[1] * state[3];
                    *state = [*sample, state[0], output, state[2]];
                    *sample = output;
                }
            }
        }
        let frames = channels[0].len();
        let mix_gain = 1.0 / channels.len() as f32;
        for frame in 0..frames {
            self.ring[self.position] = channels.iter().map(|channel| channel.get(frame).copied().unwrap_or(0.0)).sum::<f32>() * mix_gain;
            self.position = (self.position + 1) % WINDOW_LENGTH;
            self.fill += 1;
            if self.fill >= HOP {
                self.fill = 0;
                self.analyse();
            }
        }
    }
    /// Gives the settings to save, as JSON (JavaScript Object Notation): `insert`, `setup`, `depth_db`, `width`, `sens_db` and `fixed` (the static notches).
    pub fn settings(&self) -> Value {
        let fixed: Vec<Value> = self.notches[DYNAMIC..].iter().filter(|notch| notch.on).map(|notch| json!([notch.frequency.round(), notch.depth])).collect();
        json!({"insert": self.insert, "setup": self.setup, "depth_db": self.depth, "width": self.width, "sens_db": self.sensitivity, "clear": false, "fixed": fixed})
    }
    /// Changes the settings that `changes` names. `clear` forgets the dynamic notches. A wrong name or value changes nothing and is the error.
    pub fn set(&mut self, changes: &Map<String, Value>) -> Result<(), String> {
        let mut next = (self.insert, self.setup, self.depth, self.width, self.sensitivity);
        let mut clear = false;
        let mut fixed: Option<Vec<(f32, f32)>> = None;
        for (key, value) in changes {
            match key.as_str() {
                "insert" => next.0 = flag(key, value)?,
                "setup" => next.1 = flag(key, value)?,
                "depth_db" => next.2 = number(key, value, 6.0, MAXIMUM_DEPTH)?,
                "width" => next.3 = number(key, value, 10.0, 80.0)?,
                "sens_db" => next.4 = number(key, value, 6.0, 24.0)?,
                "clear" => clear = flag(key, value)?,
                "fixed" => {
                    let list = value.as_array().ok_or("fixed must be a list of [hz, depth_db]")?;
                    let mut notches = Vec::new();
                    for entry in list.iter().take(NOTCHES - DYNAMIC) {
                        let frequency = entry.get(0).and_then(Value::as_f64).ok_or("fixed: [hz, depth_db]")? as f32;
                        let depth = entry.get(1).and_then(Value::as_f64).unwrap_or(self.depth as f64) as f32;
                        if !(20.0..=20000.0).contains(&frequency) {
                            return Err(format!("fixed: {frequency} Hz is outside 20 … 20000"));
                        }
                        notches.push((frequency, depth.clamp(6.0, MAXIMUM_DEPTH)));
                    }
                    fixed = Some(notches);
                }
                _ => return Err(format!("M401F has no control '{key}'")),
            }
        }
        let width_changed = next.3 != self.width;
        (self.insert, self.setup, self.depth, self.width, self.sensitivity) = next;
        if clear {
            let upto = if self.setup { NOTCHES } else { DYNAMIC };
            self.notches[..upto].iter_mut().for_each(|notch| notch.on = false);
            self.tracks = [Track::default(); TRACKS];
        }
        if let Some(fixed_notches) = fixed {
            for (slot_index, notch) in self.notches[DYNAMIC..].iter_mut().enumerate() {
                *notch = match fixed_notches.get(slot_index) {
                    Some(&(frequency, depth)) => Notch { on: true, fixed: true, frequency, depth, ..Notch::default() },
                    None => Notch::default(),
                };
            }
            self.recoef();
        }
        if width_changed {
            self.recoef();
        }
        Ok(())
    }
    /// Gives the lamps and the screen, as JSON: `howl`, `last_hz`, `count`, `notches` and `n1` … `n12`.
    pub fn meters(&self) -> Value {
        let mut meters = json!({"lamp": self.insert, "setup": self.setup && self.insert, "howl": self.insert && self.since < 1.0, "last_hz": self.last_frequency.round(),
                           "count": self.notches.iter().filter(|notch| notch.on).count(),
                           "notches": self.notches.iter().map(|notch| if notch.on { json!({"hz": notch.frequency.round(), "depth_db": notch.depth, "fixed": notch.fixed}) } else { Value::Null }).collect::<Vec<_>>()});
        for (slot_index, notch) in self.notches.iter().enumerate() {
            meters[format!("n{}", slot_index + 1)] = json!(self.insert && notch.on);
        }
        meters
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48000;

    fn noise(seed: &mut u32, amplitude: f32) -> f32 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 17;
        *seed ^= *seed << 5;
        amplitude * ((*seed as f32 / u32::MAX as f32) * 2.0 - 1.0)
    }

    /// A band-pass (RBJ, 0 decibels at its centre), one sample at a time: the room's resonances in the loop.
    struct BandPass {
        feedforward: [f32; 3],
        feedback: [f32; 2],
        state: [f32; 4],
    }
    impl BandPass {
        fn new(frequency: f32, quality_factor: f32) -> BandPass {
            let angular_frequency = std::f32::consts::TAU * frequency / RATE as f32;
            let alpha = angular_frequency.sin() / (2.0 * quality_factor);
            let normaliser = 1.0 + alpha;
            BandPass { feedforward: [alpha / normaliser, 0.0, -alpha / normaliser], feedback: [-2.0 * angular_frequency.cos() / normaliser, (1.0 - alpha) / normaliser], state: [0.0; 4] }
        }
        fn run(&mut self, input: f32) -> f32 {
            let output = self.feedforward[0] * input + self.feedforward[1] * self.state[0] + self.feedforward[2] * self.state[1] - self.feedback[0] * self.state[2] - self.feedback[1] * self.state[3];
            self.state = [input, self.state[0], output, self.state[2]];
            output
        }
    }

    /// The simulated loop: a talker (noise, −50 decibels relative to full scale) into the module, its output back to its input after 10 milliseconds through
    /// two room resonances (2500 hertz, and 1200 hertz 2 decibels lower), the loop gain rising from −6 decibels to +3 decibels over unity in
    /// 6 seconds and held there 6 seconds more. Gives the output and the module.
    fn feedback_loop(insert: bool) -> (Vec<f32>, M401F) {
        let mut suppressor = M401F::new();
        suppressor.set(json!({"insert": insert}).as_object().unwrap()).unwrap();
        let (loop_delay, block_length, sample_count) = (480usize, 64usize, RATE as usize * 12);
        let (mut resonance_1, mut resonance_2) = (BandPass::new(2500.0, 30.0), BandPass::new(1200.0, 30.0));
        let mut output = vec![0f32; sample_count];
        let mut seed = 1234u32;
        let mut start = 0;
        while start < sample_count {
            let mut block = vec![0f32; block_length];
            for (offset, sample) in block.iter_mut().enumerate() {
                let time = (start + offset) as f32 / RATE as f32;
                let gain_decibels = (-6.0 + 9.0 * time / 6.0).min(3.0);
                let back = if start + offset >= loop_delay { output[start + offset - loop_delay] } else { 0.0 };
                let fed_back = 10f32.powf(gain_decibels / 20.0) * (resonance_1.run(back) + 0.8 * resonance_2.run(back));
                *sample = noise(&mut seed, 0.003) + fed_back;
            }
            suppressor.process(RATE, &mut [&mut block]);
            for (offset, sample) in block.iter().enumerate() {
                // a loudspeaker clips, it does not grow without end
                output[start + offset] = sample.clamp(-4.0, 4.0);
            }
            start += block_length;
        }
        (output, suppressor)
    }

    #[test]
    fn holds_a_loop_at_plus_3_decibels_under_full_scale_with_3_notches_at_most() {
        let (output, suppressor) = feedback_loop(true);
        let peak = output.iter().fold(0f32, |peak, sample| peak.max(sample.abs()));
        let count = suppressor.meters()["count"].as_u64().unwrap();
        assert!(peak < 1.0, "peak {:.2} dBFS, {}", 20.0 * peak.log10(), suppressor.meters());
        assert!((1..=3).contains(&count), "{count} notches: {}", suppressor.meters());
        // on the room's two resonances, within 10 hertz
        let frequencies: Vec<f64> = suppressor.meters()["notches"].as_array().unwrap().iter().filter_map(|notch| notch["hz"].as_f64()).collect();
        assert!(frequencies.iter().any(|frequency| (frequency - 2500.0).abs() < 10.0), "{frequencies:?}");
        // and without it the same loop howls
        let (output, _) = feedback_loop(false);
        assert!(output.iter().any(|sample| sample.abs() >= 1.0), "the loop must howl without the M401F");
    }

    #[test]
    fn a_sustained_sine_of_music_is_not_notched_in_10_seconds() {
        let mut suppressor = M401F::new();
        let mut seed = 9u32;
        let mut time = 0usize;
        for _ in 0..(RATE as usize * 10 / 256) {
            let mut left: Vec<f32> = (0..256).map(|sample_index| 0.25 * (std::f32::consts::TAU * 1000.0 * (time + sample_index) as f32 / RATE as f32).sin() + noise(&mut seed, 0.001)).collect();
            let mut right = left.clone();
            suppressor.process(RATE, &mut [&mut left, &mut right]);
            time += 256;
        }
        assert_eq!(suppressor.meters()["count"], json!(0), "{}", suppressor.meters());
    }

    #[test]
    fn static_notches_kept_clear_and_ranges() {
        let mut suppressor = M401F::new();
        suppressor.set(json!({"fixed": [[1000.0, 12.0], [3150.0, 9.0]]}).as_object().unwrap()).unwrap();
        // a 1 kilohertz tone through the static notch at 1 kilohertz: 12 decibels down, once settled
        let mut samples: Vec<f32> = (0..RATE as usize).map(|sample_index| (std::f32::consts::TAU * 1000.0 * sample_index as f32 / RATE as f32).sin()).collect();
        suppressor.process(RATE, &mut [&mut samples]);
        let root_mean_square = (samples[RATE as usize / 2..].iter().map(|sample| sample * sample).sum::<f32>() / (RATE as f32 / 2.0)).sqrt();
        let decibels = 20.0 * (root_mean_square * 2f32.sqrt()).log10();
        assert!((decibels + 12.0).abs() < 0.5, "{decibels:.2} dB at the notch");
        assert_eq!(suppressor.settings()["fixed"], json!([[1000.0, 12.0], [3150.0, 9.0]]));
        // CLEAR keeps the static ones unless SETUP is held
        suppressor.set(json!({"clear": true}).as_object().unwrap()).unwrap();
        assert_eq!(suppressor.meters()["count"], json!(2));
        suppressor.set(json!({"setup": true, "clear": true}).as_object().unwrap()).unwrap();
        assert_eq!(suppressor.meters()["count"], json!(0));
        assert!(suppressor.set(json!({"width": 5.0}).as_object().unwrap()).is_err());
        assert!(suppressor.set(json!({"depth_db": 30.0}).as_object().unwrap()).is_err());
    }
}
