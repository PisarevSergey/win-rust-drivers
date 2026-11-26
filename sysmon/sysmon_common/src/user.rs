use crate::auxiliary::*;

mod process;

pub use process::ProcessEvent;

pub const CENTRAL_WIN32_NAME: &[u16] = wchar::wchz!(r"\\.\central_cdo");

pub const IOCTL_CENTRAL_GET_EVENT: u32 =
    ctl_code(FILE_DEVICE_UNKNOWN, 0x900, METHOD_BUFFERED, FILE_READ_DATA);

#[repr(C)]
pub enum CentralEvent {
    ProcessEvent(process::ProcessEvent),
    InvalidState,
}

impl Default for CentralEvent {
    fn default() -> Self {
        CentralEvent::InvalidState
    }
}
