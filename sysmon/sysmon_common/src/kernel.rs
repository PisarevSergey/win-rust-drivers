use crate::auxiliary::*;

use core::ffi::c_void;
use core::option::Option;

pub const CENTRAL_CDO_NAME: &[u16] = wchar::wchz!(r"\Device\central_cdo");
pub const CENTRAL_DOS_NAME: &[u16] = wchar::wchz!(r"\DosDevices\central_cdo");

pub const IOCTL_CENTRAL_PROCESS_START_STOP_NOTIFY: u32 =
    ctl_code(FILE_DEVICE_UNKNOWN, 0x800, METHOD_BUFFERED, FILE_WRITE_DATA);

/// kernel only, consumed by central
#[repr(C, packed)]
pub struct ProcessNotify<'a> {
    pub pid: *const c_void,
    pub event: ProcessEventType<'a>,
}

#[repr(C)]
pub enum ProcessEventType<'a> {
    Start(&'a ProcessStartInfo<'a>),
    Exit,
}

pub struct ProcessStartInfo<'a> {
    pub ppid: *const c_void,
    pub image_path: Option<&'a [u16]>,
    pub command_line: Option<&'a [u16]>,
}
