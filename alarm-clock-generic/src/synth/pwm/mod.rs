use enum_dispatch::enum_dispatch;

use crate::synth::SynthUpdater;
#[cfg(feature = "synth-digital-wave")]
use crate::synth::pwm::wave::WaveUpdaterConfig;

#[cfg(feature = "synth-digital-wave")]
pub mod wave;

#[derive(Clone, Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum PwmUpdaterConfig {
	#[cfg(feature = "synth-digital-wave")]
	Wave(WaveUpdaterConfig),
}

#[enum_dispatch(DigitalSynthUpdater)]
pub enum DynPwmSynthUpdater {
	#[cfg(feature = "synth-digital-wave")]
	Wave(wave::WaveUpdater),
}

impl SynthUpdater<Sample<f64>> for DynPwmSynthUpdater {
	fn update<'a>(
		&mut self,
		synth_config: &super::SynthConfig,
		time_range: (embassy_time::Instant, embassy_time::Instant),
		sounds: impl Iterator<Item = &'a mut super::Sound>,
	) -> Sample<f64> {
		match self {
			Self::Wave(updater) => updater.update(synth_config, time_range, sounds),
		}
	}
}

#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub struct Sample<T> {
	pub volume: T,
}

impl From<PwmUpdaterConfig> for DynPwmSynthUpdater {
	fn from(value: PwmUpdaterConfig) -> Self {
		match value {
			#[cfg(feature = "synth-digital-wave")]
			PwmUpdaterConfig::Wave(config) => DynPwmSynthUpdater::Wave(config.into()),
		}
	}
}
