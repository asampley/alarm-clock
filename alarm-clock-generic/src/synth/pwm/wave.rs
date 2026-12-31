use embassy_time::Instant;

use super::Sample;
use crate::synth::{Sound, SynthConfig, SynthUpdater, sinr};

/// Synthesizes amplitude with pulse width, by sampling square waves
pub struct WaveUpdater {
	config: WaveUpdaterConfig,
}

impl From<WaveUpdaterConfig> for WaveUpdater {
	fn from(config: WaveUpdaterConfig) -> Self {
		Self { config }
	}
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct WaveUpdaterConfig {
	pub max_amplitude_single_note: f64,
	pub shape: WaveShape,
}

#[derive(Clone, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum WaveShape {
	Square,
	Sawtooth,
	Triangle,
	Sine,
}

impl SynthUpdater<Sample<f64>> for WaveUpdater {
	fn update<'a>(
		&mut self,
		synth_config: &SynthConfig,
		time_range: (Instant, Instant),
		sounds: impl Iterator<Item = &'a mut Sound>,
	) -> Sample<f64> {
		let mut amplitude = 0.0;

		for sound in sounds {
			let instrument_config = &synth_config.instrument_config(sound.instrument);

			amplitude += self.config.max_amplitude_single_note
				* sound.amplitude.amplitude()
				* match self.config.shape {
					WaveShape::Square => {
						if time_range.0.as_ticks() % sound.period.as_ticks()
							> sound.period.as_ticks() >> 1
						{
							1.0
						} else {
							-1.0
						}
					}
					WaveShape::Sawtooth => {
						(time_range.0.as_ticks() % sound.period.as_ticks()) as f64
							/ sound.period.as_ticks() as f64
							- 0.5
					}
					WaveShape::Triangle => {
						let period = sound.period.as_ticks();
						let rem = time_range.0.as_ticks() % period;
						if rem < period >> 1 {
							(rem << 1) as f64 / (period as f64)
						} else {
							-((rem << 1) as f64) / (period as f64) + 2.0
						}
					}
					WaveShape::Sine => {
						let period = sound.period.as_ticks();
						let sample =
							sinr((time_range.0.as_ticks() % period) as f64 / period as f64);

						//crate::warn!("{:?}, {:?}, {:?}", time_range.0.as_ticks(), period, sample);
						sample
					}
				};

			sound.amplitude.evolve(
				instrument_config.decay_constant,
				instrument_config.release_decay_constant,
				time_range.1 - time_range.0,
			);
		}

		amplitude = amplitude.clamp(-1.0, 1.0);
		if amplitude.is_nan() {
			amplitude = 0.0;
		}

		Sample { volume: amplitude }
	}
}
