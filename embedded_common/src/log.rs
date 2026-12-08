//! Structured firmware log records, forwarded to the host over USB.

use core::fmt;

use thiserror::Error;

use crate::{ActuatorCommand, ActuatorSet, FaultMask, UsbWriteError, WireError};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

/// Only "prime" for a robot with one MCU
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum Board {
    Prime,
    Secondary,
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Prime => "prime",
            Self::Secondary => "secondary",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub struct LogRecord<A> {
    pub board: Board,
    pub level: Level,
    pub uptime_ms: u32,
    pub event: Event<A>,
}

impl<A: ActuatorSet + fmt::Debug> fmt::Display for LogRecord<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{} +{}ms] {}", self.board, self.uptime_ms, self.event)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum Event<A> {
    Boot { protocol_version: u16 },
    UsbConnected,
    UsbDisconnected,
    UsbWriteFailed { error: UsbWriteError },
    FrameEncodeFailed { error: WireError },
    CommandReceived(ActuatorCommand<A>),
    CommandDecodeFailed { error: WireError, frame_len: u16 },
    CommandIgnored { command: ActuatorCommand<A>, reason: IgnoreReason },
    AngleTargetSet { actuator: A, target_rad: f32 },
    AngleTargetReached { actuator: A, error_rad: f32 },
    PidHalted { actuator: A, reason: PidHaltReason },
    DriverFaultRaised { faults: FaultMask<A> },
    DriverFaultCleared { faults: FaultMask<A> },
    SecondaryTimeout { seq: u8, waited_ms: u16 },
    SecondaryLinkError { seq: u8, error: LinkError },
    SecondarySeqMismatch { expected: u8, got: u8 },
    SecondaryRecovered { failed_requests: u16 },
    SampleFailed { channel: u8, fault: SampleFault },
    SampleRecovered { channel: u8 },
    RequestRejected { error: LinkError },
    UartReadFailed { error: UartError },
    UartWriteFailed { error: UartError },
    LogsDropped { count: u16 },
}

impl<A: ActuatorSet + fmt::Debug> fmt::Display for Event<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Boot { protocol_version } => write!(f, "booted, protocol v{protocol_version}"),
            Self::UsbConnected => f.write_str("USB host connected"),
            Self::UsbDisconnected => f.write_str("USB host disconnected"),
            Self::UsbWriteFailed { error } => write!(f, "USB write failed: {error}"),
            Self::FrameEncodeFailed { error } => {
                write!(f, "failed to encode outgoing frame: {error}")
            }
            Self::CommandReceived(command) => write!(f, "command received: {command:?}"),
            Self::CommandDecodeFailed { error, frame_len } => write!(
                f,
                "failed to decode ActuatorCommand from {frame_len}-byte frame: {error}"
            ),
            Self::CommandIgnored { command, reason } => write!(f, "ignored {command:?}: {reason}"),
            Self::AngleTargetSet { actuator, target_rad } => {
                write!(f, "{actuator} angle target set to {target_rad} rad")
            }
            Self::AngleTargetReached { actuator, error_rad } => {
                write!(f, "{actuator} reached angle target (error {error_rad} rad)")
            }
            Self::PidHalted { actuator, reason } => {
                write!(f, "{actuator} PID halted, motor stopped: {reason}")
            }
            Self::DriverFaultRaised { faults } => write!(f, "motor driver fault raised: {faults}"),
            Self::DriverFaultCleared { faults } => {
                write!(f, "motor driver fault cleared: {faults}")
            }
            Self::SecondaryTimeout { seq, waited_ms } => write!(
                f,
                "secondary did not answer request #{seq} within {waited_ms} ms"
            ),
            Self::SecondaryLinkError { seq, error } => {
                write!(f, "secondary UART link error on request #{seq}: {error}")
            }
            Self::SecondarySeqMismatch { expected, got } => write!(
                f,
                "discarded stale secondary response #{got} (waiting for #{expected})"
            ),
            Self::SecondaryRecovered { failed_requests } => write!(
                f,
                "secondary link recovered after {failed_requests} failed requests"
            ),
            Self::SampleFailed { channel, fault } => {
                write!(f, "channel {channel} sample failed: {fault}")
            }
            Self::SampleRecovered { channel } => write!(f, "channel {channel} sampling recovered"),
            Self::RequestRejected { error } => write!(f, "rejected request from prime: {error}"),
            Self::UartReadFailed { error } => write!(f, "UART read failed: {error}"),
            Self::UartWriteFailed { error } => write!(f, "UART write failed: {error}"),
            Self::LogsDropped { count } => write!(f, "{count} log records dropped (queue full)"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum UartError {
    #[error("RX FIFO overrun")]
    Overrun,
    #[error("break condition")]
    Break,
    #[error("parity error")]
    Parity,
    #[error("framing error")]
    Framing,
    #[error("unknown UART error")]
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum LinkError {
    #[error("uart: {0}")]
    Uart(UartError),
    #[error("decode: {0}")]
    Decode(WireError),
    #[error("encode: {0}")]
    Encode(WireError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum SampleFault {
    #[error("channel out of range")]
    InvalidChannel,
    #[error("ADC conversion failed")]
    AdcConversionFailed,
    #[error("sample missing from response")]
    Missing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum IgnoreReason {
    #[error("actuator has no position sensor, angle control unavailable")]
    NoAngleControl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[cfg_attr(feature = "std", derive(bincode::Encode, bincode::Decode))]
pub enum PidHaltReason {
    #[error("position sensor reading unavailable")]
    PositionUnavailable,
}
