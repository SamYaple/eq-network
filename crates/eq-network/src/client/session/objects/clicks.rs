//! Bounded provisional object clicks, not station custody or pickup authority.
use std::{collections::BTreeMap, time::Instant};

#[derive(Debug, Default)]
pub(super) struct Clicks {
    entries: BTreeMap<u32, Option<(u64, u16, Instant, Instant)>>,
    exhausted: bool,
}
impl Clicks {
    pub(super) fn record(
        &mut self,
        id: u32,
        admission: u64,
        actor: u16,
        placement: Instant,
        sent: Instant,
        idle: bool,
    ) {
        if let Some(entry) = self.entries.get_mut(&id) {
            *entry = None;
            return;
        }
        if self.entries.len() >= 64 {
            self.exhausted = true;
            return;
        }
        self.entries
            .insert(id, idle.then_some((admission, actor, placement, sent)));
    }
    pub(super) fn expected(
        &self,
        id: u32,
        admission: u64,
        actor: u32,
        placement: Option<Instant>,
        now: Instant,
    ) -> bool {
        !self.exhausted
            && self
                .entries
                .get(&id)
                .copied()
                .flatten()
                .is_some_and(|(visit, own, placed, sent)| {
                    visit == admission
                        && u32::from(own) == actor
                        && placement == Some(placed)
                        && now >= sent
                        && now.duration_since(sent) < super::super::tradeskills::OPEN_WINDOW
                })
    }
    pub(super) fn retire(&mut self, id: u32) {
        if let Some(entry) = self.entries.get_mut(&id) {
            *entry = None;
        }
    }
    pub(super) fn retire_all(&mut self) {
        for entry in self.entries.values_mut() {
            *entry = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clicks_require_exact_identity_and_expire_without_recycling_tombstones() {
        let now = Instant::now();
        let mut clicks = Clicks::default();
        clicks.record(1, 5, 7, now, now, true);
        assert!(clicks.expected(1, 5, 7, Some(now), now));
        for (visit, actor, placed) in [(6, 7, Some(now)), (5, 8, Some(now)), (5, 7, None)] {
            assert!(!clicks.expected(1, visit, actor, placed, now));
        }
        assert!(!clicks.expected(
            1,
            5,
            7,
            Some(now),
            now + super::super::super::tradeskills::OPEN_WINDOW
        ));
        clicks.record(1, 5, 7, now, now, true);
        assert!(!clicks.expected(1, 5, 7, Some(now), now));
    }
    #[test]
    fn independent_clicks_do_not_reserve_custody_and_overflow_fails_closed() {
        let now = Instant::now();
        let mut clicks = Clicks::default();
        for id in 0..64 {
            clicks.record(id, 5, 7, now, now, true);
        }
        assert!(clicks.expected(1, 5, 7, Some(now), now));
        assert!(clicks.expected(2, 5, 7, Some(now), now));
        clicks.record(64, 5, 7, now, now, true);
        assert_eq!(clicks.entries.len(), 64);
        assert!(!clicks.expected(1, 5, 7, Some(now), now));
    }
}
