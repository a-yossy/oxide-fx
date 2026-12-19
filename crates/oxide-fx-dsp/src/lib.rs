#![no_std]

pub struct Gain {
    gain: f32,
}

impl Gain {
    pub const fn new(gain: f32) -> Self {
        Self { gain }
    }

    pub fn set_gain(&mut self, gain: f32) {
        self.gain = gain;
    }

    #[inline]
    pub fn process(&self, input: f32) -> f32 {
        input * self.gain
    }

    pub fn process_block(&self, buffer: &mut [f32]) {
        for sample in buffer {
            *sample = self.process(*sample);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_gain() {
        let gain = Gain::new(1.0);

        assert_eq!(gain.process(0.5), 0.5);
    }

    #[test]
    fn amplification() {
        let gain = Gain::new(2.0);

        assert_eq!(gain.process(0.25), 0.5);
    }

    #[test]
    fn process_block() {
        let gain = Gain::new(2.0);
        let mut buffer = [0.0, 0.25, -0.25, 0.5];

        gain.process_block(&mut buffer);

        assert_eq!(buffer, [0.0, 0.5, -0.5, 1.0]);
    }

    #[test]
    fn update_gain() {
        let mut gain = Gain::new(1.0);
        gain.set_gain(0.5);

        assert_eq!(gain.process(1.0), 0.5);
    }
}
