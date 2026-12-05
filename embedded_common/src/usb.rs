//! MCU ↔ host USB protocol.

use thiserror::Error;

use crate::{FaultMask, LogRecord};

/// One frame from the host side MCU. The host sends a bare
/// `ActuatorCommand` in the other direction.
///
/// `A` is the actuator type, `S` is sensor reading struct.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum FromMcu<A, S> {
    Sensors(S),
    /// Sent on change and as a link heartbeat (250ms)
    DriverFaults(FaultMask<A>),
    Log(LogRecord<A>),
}

impl<A, S: Default> Default for FromMcu<A, S> {
    fn default() -> Self {
        Self::Sensors(S::default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum UsbWriteError {
    #[error("endpoint buffer overflow")]
    BufferOverflow,
    #[error("endpoint disabled (host detached)")]
    Disabled,
}

