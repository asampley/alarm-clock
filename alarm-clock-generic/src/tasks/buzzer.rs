use core::cmp::min;

use embassy_time::{Duration, Instant, Timer};
use embedded_hal::digital::OutputPin;
use embedded_hal::pwm::SetDutyCycle;

use crate::channel::MidiNoteReceiver;
use crate::channel::message::SynthMessage;
use crate::error;
use crate::synth::digital::{DynDigitalSynthUpdater, Pulse};
use crate::synth::pwm::{DynPwmSynthUpdater, Sample};
use crate::synth::{Synth, SynthUpdater};
use crate::{CONFIG, SYNTH_NOTES};

pub enum BuzzerPin<DigitalPin, PwmPin>
where
	DigitalPin: OutputPin,
	<DigitalPin as embedded_hal::digital::ErrorType>::Error: defmt_or_log::FormatOrDebug,
	PwmPin: SetDutyCycle,
	<PwmPin as embedded_hal::pwm::ErrorType>::Error: defmt_or_log::FormatOrDebug,
{
	Digital(DigitalPin),
	Pwm(PwmPin),
}

enum Buzzer<DigitalPin, PwmPin>
where
	DigitalPin: OutputPin,
	<DigitalPin as embedded_hal::digital::ErrorType>::Error: defmt_or_log::FormatOrDebug,
	PwmPin: SetDutyCycle,
	<PwmPin as embedded_hal::pwm::ErrorType>::Error: defmt_or_log::FormatOrDebug,
{
	Digital(DigitalPin, DynDigitalSynthUpdater),
	Pwm(PwmPin, DynPwmSynthUpdater),
}

pub async fn update_buzzer<DigitalPin, PwmPin>(
	note_receiver: MidiNoteReceiver,
	buzzer: BuzzerPin<DigitalPin, PwmPin>,
	mut synth: Synth<SYNTH_NOTES>,
) where
	DigitalPin: OutputPin,
	<DigitalPin as embedded_hal::digital::ErrorType>::Error: defmt_or_log::FormatOrDebug,
	PwmPin: SetDutyCycle,
	<PwmPin as embedded_hal::pwm::ErrorType>::Error: defmt_or_log::FormatOrDebug,
{
	let mut last_time = Instant::from_ticks(0);
	let mut buzzer = match buzzer {
		BuzzerPin::Digital(pin) => {
			let config = &CONFIG.digital_updater_config;
			Buzzer::Digital(pin, config.style.updater(config.clone()))
		}
		BuzzerPin::Pwm(pin) => {
			let config = &CONFIG.pwm_updater_config;
			Buzzer::Pwm(pin, config.clone().into())
		}
	};

	loop {
		if !synth.will_play() {
			apply_message(&mut synth, note_receiver.receive().await);

			// time starts now when playing starts
			if synth.will_play() {
				last_time = Instant::now();
			}
		} else {
			let new_time = match &buzzer {
				// Digital awaits automatically
				Buzzer::Digital(_, _) => Instant::now(),
				// Pwm we set how long we want it to wait
				Buzzer::Pwm(_, _) => min(Instant::now(), Instant::now() + Duration::from_hz(20000)),
			};

			match &mut buzzer {
				Buzzer::Digital(pin, updater) => {
					let _ = drive_buzzer_digital(&mut synth, updater, pin, (last_time, new_time))
						.await
						.inspect_err(|e| error!("Error while driving buzzer: {:?}", e));
				}
				Buzzer::Pwm(pin, updater) => {
					let _ = drive_buzzer_pwm(&mut synth, updater, pin, (last_time, new_time))
						.inspect_err(|e| error!("Error while driving buzzer: {:?}", e));

					if new_time > Instant::now() {
						crate::warn!("Buzzer is slow to update");
					}

					Timer::at(new_time).await
				}
			};

			if let Ok(message) = note_receiver.try_receive() {
				apply_message(&mut synth, message);
			}

			last_time = new_time;
		}
	}
}

async fn drive_buzzer_digital<Pin: OutputPin, Updater: SynthUpdater<Pulse>, const N: usize>(
	synth: &mut Synth<N>,
	updater: &mut Updater,
	buzzer: &mut Pin,
	time_range: (Instant, Instant),
) -> Result<(), Pin::Error> {
	let pulse = synth.update(updater, time_range);
	if pulse.on.as_ticks() > 0 {
		buzzer.set_high()?;
		embassy_time::block_for(pulse.on);
		buzzer.set_low()?;
	}
	Timer::after(pulse.off).await;

	Ok(())
}

fn drive_buzzer_pwm<Pin: SetDutyCycle, Updater: SynthUpdater<Sample<f64>>, const N: usize>(
	synth: &mut Synth<N>,
	updater: &mut Updater,
	mut buzzer: Pin,
	time_range: (Instant, Instant),
) -> Result<(), Pin::Error> {
	let sample = synth.update(updater, time_range);
	buzzer.set_duty_cycle_percent(((50.0 + sample.volume * 50.0) as u8).clamp(0, 100))
}

fn apply_message<const N: usize>(synth: &mut Synth<N>, message: SynthMessage) {
	match message {
		SynthMessage::Midi { channel, message } => {
			let _ = synth
				.process_midi(channel, message)
				.inspect_err(|e| error!("Error while processing midi message: {:?}", e));
		}
		SynthMessage::Clear => synth.stop(),
	}
}
