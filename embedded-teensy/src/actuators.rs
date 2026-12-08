use defmt::info;
use embedded_common::barbie::Actuator;
use embedded_common::Direction;

pub struct ActuatorDriver {
    pub which: Actuator,
}

/// Currently just a stand-in that logs what the real version would do
impl ActuatorDriver {
    pub fn new(which: Actuator) -> Self {
        Self { which }
    }

    pub fn drive(&mut self, speed: u16, direction: Direction) {
        info!(
            "[stand-in] {} drive: speed {}, {}",
            self.which, speed, direction
        );
    }

    pub fn sleep(&mut self) {
        info!("[stand-in] {} sleep", self.which);
    }
}

/// Stand-in for the Pico's `FaultDetector`, which reads a driver's FLT pin
/// (active low). This one never reports a fault until the actuator-outputs
/// stage wires up the real pins.
pub struct FaultDetector {
    pub which: Actuator,
}

impl FaultDetector {
    pub fn new(which: Actuator) -> Self {
        Self { which }
    }

    pub fn is_faulted(&self) -> bool {
        false
    }
}
