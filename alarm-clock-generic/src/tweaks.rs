use crate::synth::{SynthConfig, digital::DigitalUpdaterConfig, pwm::PwmUpdaterConfig};

pub struct Config {
	pub button_bounce_ms: u64,

	pub brightness: u8,
	pub scroll_delay_ms: u64,
	pub ascii_uppercase: bool,

	pub synth_config: SynthConfig,
	pub digital_updater_config: DigitalUpdaterConfig,
	pub pwm_updater_config: PwmUpdaterConfig,
}
