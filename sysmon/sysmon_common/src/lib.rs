#![no_std]

mod auxiliary;
mod kernel;
mod user;

pub use user::{CENTRAL_WIN32_NAME, CentralEvent, IOCTL_CENTRAL_GET_EVENT, ProcessEvent};

pub use kernel::{
    CENTRAL_CDO_NAME, CENTRAL_DOS_NAME, IOCTL_CENTRAL_PROCESS_START_STOP_NOTIFY, ProcessEventType,
    ProcessNotify, ProcessStartInfo,
};
