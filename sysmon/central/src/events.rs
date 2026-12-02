use alloc::collections::TryReserveError;
use alloc::collections::vec_deque::VecDeque;
use core::ffi::c_void;
use core::result::Result;

#[derive(Default)]
pub struct SystemEvents {
    events: VecDeque<SystemEvent>,
}

impl SystemEvents {
    pub fn try_push_back(&mut self, event: SystemEvent) -> Result<(), TryReserveError> {
        self.events.try_reserve(1)?;
        self.events.push_back(event);

        Ok(())
    }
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
