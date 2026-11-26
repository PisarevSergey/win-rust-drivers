#[repr(C)]
pub enum ProcessEvent {
    Start(ProcessStartInfo),
    Exit(ProcessExitInfo),
}

#[repr(C)]
pub struct ProcessStartInfo {
    pid: u64,
}

#[repr(C)]
pub struct ProcessExitInfo {
    pid: u64,
}
