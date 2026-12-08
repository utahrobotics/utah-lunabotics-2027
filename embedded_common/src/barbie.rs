//! Barbie: prime + secondary RP2040. Robot specific types and
//! aliases binding the generic types.

pub const PRIME_PICO_SERIAL: &str = "USR-PICO-PRIME";
pub const SECONDARY_PICO_SERIAL: &str = "USR-PICO-SECONDARY";

pub type ActuatorCommand = crate::ActuatorCommand<Actuator>;
pub type FaultMask = crate::FaultMask<Actuator>;
pub type Event = crate::Event<Actuator>;
pub type LogRecord = crate::LogRecord<Actuator>;
pub type FromMcu = crate::FromMcu<Actuator, SensorReading>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
#[repr(u8)]
pub enum Actuator {
    Lift = 0,
    Bucket = 1,
    Dumper = 2,
    Fan = 3,
}

/// full sweep of the secondary mux. `None` means the read failed.
/// Values are raw 12-bit ADC counts.
///
///   0  = M1_CS        (Motor 1 current sense)
///   1  = M2_CS        (Motor 2 current sense)
///   2  = M3_CS        (Motor 3 current sense)
///   3  = M4_CS        (Motor 4 current sense)
///   4  = M1_THERM     (Motor 1 thermistor)
///   5  = M2_THERM     (Motor 2 thermistor)
///   6  = M3_THERM     (Motor 3 thermistor)
///   7  = M4_THERM     (Motor 4 thermistor)
///   8  = DRIVE1_HE    (Drive 1 hall-effect sensor)
///   9  = DRIVE2_HE    (Drive 2 hall-effect sensor)
///   10 = AMB_THERM    (Ambient thermistor)
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub struct SensorReading {
    pub m1_cs: Option<u16>,
    pub m2_cs: Option<u16>,
    pub m3_cs: Option<u16>,
    pub m4_cs: Option<u16>,
    pub m1_therm: Option<u16>,
    pub m2_therm: Option<u16>,
    pub m3_therm: Option<u16>,
    pub m4_therm: Option<u16>,
    pub drive1_he: Option<u16>,
    pub drive2_he: Option<u16>,
    pub amb_therm: Option<u16>,
}
