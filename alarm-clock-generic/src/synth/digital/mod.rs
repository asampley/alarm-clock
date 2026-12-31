use embassy_time::Duration;

use crate::synth::SynthUpdater;

#[cfg(feature = "synth-pulse")]
pub mod pulse;

#[cfg(feature = "synth-sample")]
pub mod sample;

#[derive(Clone, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct DigitalUpdaterConfig {
	pub max_note_half_delay_us: u64,
	pub style: DigitalUpdaterStyle,
}

#[derive(Clone, Copy, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum DigitalUpdaterStyle {
	#[cfg(feature = "synth-pulse")]
	Pulse,
	#[cfg(feature = "synth-sample")]
	Sample,
}

pub enum DynDigitalSynthUpdater {
	#[cfg(feature = "synth-pulse")]
	Pulse(pulse::PulseUpdater),
	#[cfg(feature = "synth-sample")]
	Sample(sample::SampleUpdater),
}

impl SynthUpdater<Pulse> for DynDigitalSynthUpdater {
	fn update<'a>(
		&mut self,
		synth_config: &super::SynthConfig,
		time_range: (embassy_time::Instant, embassy_time::Instant),
		sounds: impl Iterator<Item = &'a mut super::Sound>,
	) -> Pulse {
		match self {
			Self::Pulse(updater) => updater.update(synth_config, time_range, sounds),
			Self::Sample(updater) => updater.update(synth_config, time_range, sounds),
		}
	}
}

#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Pulse {
	pub on: Duration,
	pub off: Duration,
}

impl DigitalUpdaterStyle {
	pub fn updater(&self, config: DigitalUpdaterConfig) -> DynDigitalSynthUpdater {
		match self {
			#[cfg(feature = "synth-pulse")]
			Self::Pulse => DynDigitalSynthUpdater::Pulse(pulse::PulseUpdater { config }),
			#[cfg(feature = "synth-pulse")]
			Self::Sample => DynDigitalSynthUpdater::Sample(sample::SampleUpdater { config }),
		}
	}
}
