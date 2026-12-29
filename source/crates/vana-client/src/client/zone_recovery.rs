//! Bounded scene recovery after the server has chosen a destination.
//! This never sends a second transfer request or changes the character's position.
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Handoff {
    pub(super) ticket: Option<Instant>,
    pub(super) failed: bool,
    retried: bool,
}
#[derive(Debug, PartialEq)]
pub(super) enum Action {
    Wait,
    Reload,
    Exit,
}
impl Handoff {
    pub(super) fn action(&mut self, now: Instant) -> Action {
        let Some(t) = self.ticket else { return Action::Wait };
        if !self.failed && now.saturating_duration_since(t) < Duration::from_secs(if self.retried { 60 } else { 30 }) {
            return Action::Wait;
        }
        self.failed = false;
        if self.retried {
            self.ticket = None;
            return Action::Exit;
        }
        self.ticket = Some(now);
        self.retried = true;
        Action::Reload
    }
}
#[test]
fn one_reload_then_stop() {
    let t = Instant::now();
    let mut h = Handoff { ticket: Some(t), ..Default::default() };
    assert_eq!(h.action(t + Duration::from_secs(29)), Action::Wait);
    assert_eq!(h.action(t + Duration::from_secs(30)), Action::Reload);
    assert_ne!(h.ticket, Some(t));
    assert_eq!(h.action(t + Duration::from_secs(89)), Action::Wait);
    assert_eq!(h.action(t + Duration::from_secs(90)), Action::Exit);
    assert_eq!(h.action(t + Duration::from_secs(200)), Action::Wait);
    let mut failed = Handoff { ticket: Some(t), failed: true, ..Default::default() };
    assert_eq!(failed.action(t + Duration::from_millis(1)), Action::Reload);
    failed.failed = true;
    assert_eq!(failed.action(t + Duration::from_millis(3)), Action::Exit);
}
