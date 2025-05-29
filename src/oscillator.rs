// src/oscillator.rs
use crate::envelope::AdsrEnvelope; // Will need this if FmOscillator uses AdsrEnvelope directly
use std::f32::consts::PI;
use rodio::Source;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Waveform {
    Sine,
    Square,
    Sawtooth,
    Triangle,
}

pub fn generate_sample(waveform: Waveform, phase: f32) -> f32 {
    match waveform {
        Waveform::Sine => (phase * 2.0 * PI).sin(),
        Waveform::Square => {
            if phase < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Waveform::Sawtooth => (phase * 2.0) - 1.0, // Ramps -1 to 1
        Waveform::Triangle => {
            if phase < 0.5 {
                4.0 * phase - 1.0 // Ramps -1 to 1 over first half
            } else {
                1.0 - (4.0 * (phase - 0.5)) // Ramps 1 to -1 over second half
            }
        }
    }
}

#[derive(Clone)] // FmOscillator can be cloned now
pub struct FmOscillator {
    carrier_waveform: Waveform,
    modulator_waveform: Waveform,
    carrier_frequency: f32,
    modulator_frequency: f32,
    modulation_index: f32,
    sample_rate: u32,
    carrier_phase: f32,
    modulator_phase: f32,
    envelope: AdsrEnvelope,
}

impl FmOscillator {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sample_rate: u32, 
        carrier_waveform: Waveform,
        modulator_waveform: Waveform,
        carrier_frequency: f32, 
        modulator_frequency: f32, 
        modulation_index: f32,
        attack_time: f32,
        decay_time: f32,
        sustain_level: f32,
        release_time: f32,
    ) -> Self {
        FmOscillator {
            carrier_waveform,
            modulator_waveform,
            carrier_frequency,
            modulator_frequency,
            modulation_index,
            sample_rate,
            carrier_phase: 0.0,
            modulator_phase: 0.0,
            envelope: AdsrEnvelope::new(sample_rate, attack_time, decay_time, sustain_level, release_time),
        }
    }

    pub fn trigger(&mut self) {
        self.envelope.note_on();
        self.carrier_phase = 0.0; // Reset phase for consistent sound on trigger
        self.modulator_phase = 0.0;
    }
}

impl Iterator for FmOscillator {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if !self.envelope.is_active() {
            return None;
        }

        let modulator_value = generate_sample(self.modulator_waveform, self.modulator_phase);
        self.modulator_phase = (self.modulator_phase + self.modulator_frequency / self.sample_rate as f32) % 1.0;

        let instantaneous_frequency = self.carrier_frequency + modulator_value * self.modulation_index * self.modulator_frequency;
        let carrier_value = generate_sample(self.carrier_waveform, self.carrier_phase);
        self.carrier_phase = (self.carrier_phase + instantaneous_frequency / self.sample_rate as f32) % 1.0;

        let envelope_value = self.envelope.next_sample_value();
        Some(carrier_value * envelope_value)
    }
}

impl Source for FmOscillator {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { self.sample_rate }
    fn total_duration(&self) -> Option<Duration> { None }
}
