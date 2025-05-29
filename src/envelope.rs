// src/envelope.rs

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum EnvelopeState {
    Attack,
    Decay,
    Sustain,
    Release,
    Off,
}

#[derive(Clone, Copy, Debug)] // Added Debug for AdsrEnvelope
pub struct AdsrEnvelope {
    attack_time: f32,  // seconds
    decay_time: f32,   // seconds
    sustain_level: f32, // 0.0 to 1.0
    release_time: f32, // seconds
    sample_rate: u32,

    state: EnvelopeState,
    current_level: f32,
    time_in_state: f32, // seconds
    attack_rate: f32,   // level per sample
    decay_rate: f32,    // level per sample
    release_rate: f32,  // level per sample
}

impl AdsrEnvelope {
    pub fn new(sample_rate: u32, attack_time: f32, decay_time: f32, sustain_level: f32, release_time: f32) -> Self {
        let mut env = AdsrEnvelope {
            attack_time,
            decay_time,
            sustain_level,
            release_time,
            sample_rate,
            state: EnvelopeState::Off, // Start in Off state
            current_level: 0.0,
            time_in_state: 0.0,
            attack_rate: 0.0, 
            decay_rate: 0.0,
            release_rate: 0.0,
        };
        env.recalculate_rates(); // Calculate initial rates
        env
    }

    fn recalculate_rates(&mut self) {
        self.attack_rate = if self.attack_time > 0.0 { 1.0 / (self.attack_time * self.sample_rate as f32) } else { f32::MAX };
        self.decay_rate = if self.decay_time > 0.0 { (1.0 - self.sustain_level) / (self.decay_time * self.sample_rate as f32) } else { f32::MAX };
        // Ensure release_rate is calculated based on sustain_level if current_level is not yet set (e.g. during init)
        // or current_level if in sustain/release phase.
        let level_to_release_from = if self.state == EnvelopeState::Sustain || self.state == EnvelopeState::Release {
            self.current_level
        } else {
            self.sustain_level // Default to sustain_level for initial calculation
        };
        self.release_rate = if self.release_time > 0.0 { level_to_release_from / (self.release_time * self.sample_rate as f32) } else { f32::MAX };
    }

    pub fn next_sample_value(&mut self) -> f32 {
        match self.state {
            EnvelopeState::Attack => {
                self.current_level += self.attack_rate;
                if self.current_level >= 1.0 {
                    self.current_level = 1.0;
                    self.state = EnvelopeState::Decay;
                    self.time_in_state = 0.0;
                    self.recalculate_rates(); // Recalculate for decay
                }
            }
            EnvelopeState::Decay => {
                self.current_level -= self.decay_rate;
                if self.current_level <= self.sustain_level {
                    self.current_level = self.sustain_level;
                    self.state = EnvelopeState::Sustain;
                    self.time_in_state = 0.0;
                    self.recalculate_rates(); // Recalculate for sustain/release
                }
            }
            EnvelopeState::Sustain => {
                self.time_in_state += 1.0 / self.sample_rate as f32;
                if self.time_in_state > 1.0 { // Sustain for 1 second then release (temporary)
                    self.state = EnvelopeState::Release;
                    self.time_in_state = 0.0;
                    self.recalculate_rates(); // Recalculate for release from current level
                }
            }
            EnvelopeState::Release => {
                self.current_level -= self.release_rate;
                if self.current_level <= 0.0 {
                    self.current_level = 0.0;
                    self.state = EnvelopeState::Off;
                }
            }
            EnvelopeState::Off => {
                self.current_level = 0.0;
            }
        }
        // self.time_in_state is managed per state, not globally incremented here anymore.
        self.current_level
    }

    pub fn note_on(&mut self) {
        self.state = EnvelopeState::Attack;
        self.current_level = 0.0;
        self.time_in_state = 0.0;
        self.recalculate_rates();
    }

    // pub fn note_off(&mut self) { // To be used later
    //     if self.state != EnvelopeState::Off { // Only transition if not already off
    //         self.state = EnvelopeState::Release;
    //         self.time_in_state = 0.0;
    //         self.recalculate_rates(); // Recalculate release rate based on current level
    //     }
    // }

    pub fn is_active(&self) -> bool {
        self.state != EnvelopeState::Off
    }
}
