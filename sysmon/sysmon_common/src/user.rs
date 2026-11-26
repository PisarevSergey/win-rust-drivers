use crate::auxiliary::*;

pub const CENTRAL_WIN32_NAME: &[u16] = wchar::wchz!(r"\\.\central_cdo");

pub const IOCTL_CENTRAL_GET_EVENT: u32 =
    ctl_code(FILE_DEVICE_UNKNOWN, 0x900, METHOD_BUFFERED, FILE_READ_DATA);
