//! Bounded provisional object clicks, not station custody or pickup authority.
use std::{collections::BTreeMap, time::Instant};

#[derive(Clone, Copy, Debug)]
struct Click {
    admission: u64,
    actor: u16,
    placement: Instant,
    sent: Instant,
}
#[derive(Debug)]
struct Entry {
    candidate: Option<Click>,
    revision: u64,
}

#[derive(Debug, Default)]
pub(super) struct Clicks {
    entries: BTreeMap<u32, Entry>,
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
            entry.candidate = None;
            if let Some(next) = entry.revision.checked_add(1) {
                entry.revision = next;
            } else {
                self.exhausted = true;
            }
            return;
        }
        if self.entries.len() >= 64 {
            self.exhausted = true;
            return;
        }
        self.entries.insert(
            id,
            Entry {
                candidate: idle.then_some(Click {
                    admission,
                    actor,
                    placement,
                    sent,
                }),
                revision: 1,
            },
        );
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
                .and_then(|entry| entry.candidate)
                .is_some_and(|click| {
                    click.admission == admission
                        && u32::from(click.actor) == actor
                        && placement == Some(click.placement)
                        && now >= click.sent
                        && now.duration_since(click.sent) < super::super::tradeskills::OPEN_WINDOW
                })
    }
    pub(super) fn revision(&self, id: u32) -> Option<u64> {
        self.entries.get(&id).map(|entry| entry.revision)
    }
    pub(super) fn rearm(&mut self, id: u32, revision: u64) {
        if !self.exhausted
            && self
                .entries
                .get(&id)
                .is_some_and(|entry| entry.candidate.is_none() && entry.revision == revision)
        {
            self.entries.remove(&id);
        }
    }
    pub(super) fn consume(&mut self, id: u32) {
        if let Some(entry) = self.entries.get_mut(&id) {
            entry.candidate = None;
        }
    }
    /// Delivery news retires pending solicitations, not a confirmed station's
    /// close origin: station returns can also update the cursor.
    pub(super) fn retire_pending(&mut self) {
        for entry in self.entries.values_mut() {
            entry.candidate = None;
        }
    }
    pub(super) fn retire(&mut self, id: u32) {
        if let Some(entry) = self.entries.get_mut(&id) {
            entry.candidate = None;
            if let Some(next) = entry.revision.checked_add(1) {
                entry.revision = next;
            } else {
                self.exhausted = true;
            }
        }
    }
    pub(super) fn retire_all(&mut self) {
        self.retire_except(None);
    }
    pub(super) fn retire_except(&mut self, kept: Option<u32>) {
        for (&id, entry) in &mut self.entries {
            if kept == Some(id) {
                continue;
            }
            entry.candidate = None;
            if let Some(next) = entry.revision.checked_add(1) {
                entry.revision = next;
            } else {
                self.exhausted = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settled_unique_revision_rearms_but_duplicate_attempts_do_not() {
        let now = Instant::now();
        let mut clicks = Clicks::default();
        clicks.record(71, 5, 7, now, now, true);
        let revision = clicks.revision(71).unwrap();
        clicks.consume(71);
        clicks.retire_pending();
        clicks.rearm(71, revision);
        assert!(
            !clicks.expected(71, 5, 7, Some(now), now),
            "release alone does not solicit a reply"
        );
        clicks.record(71, 5, 7, now, now, true);
        assert!(clicks.expected(71, 5, 7, Some(now), now));
        let revision = clicks.revision(71).unwrap();
        clicks.consume(71);
        clicks.record(71, 5, 7, now, now, false);
        clicks.rearm(71, revision);
        clicks.record(71, 5, 7, now, now, true);
        assert!(!clicks.expected(71, 5, 7, Some(now), now));
    }

    #[test]
    fn retirement_after_a_grant_prevents_rearming_its_old_revision() {
        let now = Instant::now();
        let mut clicks = Clicks::default();
        clicks.record(71, 5, 7, now, now, true);
        let revision = clicks.revision(71).unwrap();
        clicks.consume(71);
        clicks.retire_all();
        clicks.rearm(71, revision);
        clicks.record(71, 5, 7, now, now, true);
        assert!(!clicks.expected(71, 5, 7, Some(now), now));
    }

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
