use alloc::collections::vec_deque::VecDeque;

#[derive(Default)]
pub struct SystemEvents {
    events: VecDeque<SystemEvent>,
}

enum SystemEvent {
    ProcessStart(ProcessStartEvent),
    ProcessExit(ProcessExitEvent),
}

struct ProcessStartEvent {
    pid: u64,
}

struct ProcessExitEvent {
    pid: u64,
}
