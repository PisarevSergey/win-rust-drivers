use alloc::collections::vec_deque::VecDeque;
use core::ffi::c_void;

#[derive(Default)]
pub struct SystemEvents {
    events: VecDeque<SystemEvent>,
}

pub enum SystemEvent {
    ProcessStart(ProcessStartEvent),
    ProcessExit(ProcessExitEvent),
}

pub struct ProcessStartEvent {
    pub pid: *const c_void,
}

pub struct ProcessExitEvent {
    pub pid: *const c_void,
}
