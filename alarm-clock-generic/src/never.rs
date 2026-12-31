// These traits are not implemented for never type. This fills some gaps.
#[derive(Debug)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Never {}

impl embedded_hal::digital::Error for Never {
	fn kind(&self) -> embedded_hal::digital::ErrorKind {
		unreachable!()
	}
}

impl embedded_hal::pwm::Error for Never {
	fn kind(&self) -> embedded_hal::pwm::ErrorKind {
		unreachable!()
	}
}

impl embedded_hal::digital::ErrorType for Never {
	type Error = Never;
}

impl embedded_hal::pwm::ErrorType for Never {
	type Error = Never;
}

impl embedded_hal::digital::OutputPin for Never {
	fn set_low(&mut self) -> Result<(), Self::Error> {
		unreachable!()
	}

	fn set_high(&mut self) -> Result<(), Self::Error> {
		unreachable!()
	}
}

impl embedded_hal::pwm::SetDutyCycle for Never {
	fn max_duty_cycle(&self) -> u16 {
		unreachable!()
	}

	fn set_duty_cycle(&mut self, _duty: u16) -> Result<(), Self::Error> {
		unreachable!()
	}
}
