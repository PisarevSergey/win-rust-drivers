use alloc::collections::vec_deque::VecDeque;

pub struct SystemEvents {
    events: VecDeque<SystemEvent>,
}

struct SystemEvent {}
