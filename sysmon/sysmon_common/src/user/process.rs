#[repr(C)]
pub enum ProcessEvent {
    Start(ProcessStartInfo),
    Exit(ProcessExitInfo),
}

#[repr(C)]
pub struct ProcessStartInfo {
    pub pid: u64,
}

#[repr(C)]
pub struct ProcessExitInfo {
    pub pid: u64,
}
