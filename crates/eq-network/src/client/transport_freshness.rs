//! A live owner clock, independent of gameplay events and their fallible delivery.
use std::{sync::Arc, time::Instant};

/// Current live zone receive clock. It conveys no gameplay or connection grant.
#[derive(Clone, Copy, Debug)]
pub enum ReceiveClock {
    /// No currently usable admitted zone owner exposes a receive timestamp.
    Unavailable,
    /// The actual transport owner's last accepted receive processing time.
    Active {
        /// Exact current zone admission, never a display label.
        session_id: u64,
        /// In-process monotonic processing time, not a serializable wire timestamp.
        received_at: Instant,
    },
}

/// Latest live receive observation from one worker attempt.
#[derive(Clone, Copy, Debug)]
pub struct TransportFreshness {
    /// SDK attempt identity, shared with other typed attempt observations.
    pub run_id: u64,
    /// A current zone owner's exact clock, or its retirement.
    pub clock: ReceiveClock,
}

pub(super) type Observer = Arc<dyn Fn(TransportFreshness) + Send + Sync>;

/// Single producer state; the callback only replaces a host's latest observation.
#[derive(Default)]
pub(super) struct Projection {
    observer: Option<Observer>,
    run_id: u64,
    active: Option<(u64, Instant)>,
}

impl Projection {
    pub(super) fn new(run_id: u64, observer: Option<Observer>) -> Self {
        Self {
            observer,
            run_id,
            active: None,
        }
    }
    pub(super) fn registered(&self) -> bool {
        self.observer.is_some()
    }
    pub(super) fn reset(&mut self, run_id: u64) {
        self.retire();
        self.run_id = run_id;
    }
    pub(super) fn retire(&mut self) {
        self.observe(None);
    }
    pub(super) fn observe(&mut self, active: Option<(u64, Instant)>) {
        let Some(observer) = &self.observer else {
            return;
        };
        if active == self.active {
            return;
        }
        self.active = active;
        let clock = active.map_or(ReceiveClock::Unavailable, |(session_id, received_at)| {
            ReceiveClock::Active {
                session_id,
                received_at,
            }
        });
        observer(TransportFreshness {
            run_id: self.run_id,
            clock,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::{Client, ClientConfig, ClientIdentity, Events};
    use std::sync::Mutex;

    #[test]
    fn public_builder_registers_only_the_independent_observer_and_reset_retires_old_run() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let copy = Arc::clone(&seen);
        let config = ClientConfig::new("ACCOUNT", "PASSWORD", "Test Server", "Tester");
        let client = Client::new(config.clone(), ClientIdentity::new("device", "user"))
            .unwrap()
            .with_transport_freshness(Arc::new(move |clock| copy.lock().unwrap().push(clock)));
        let mut calls = 0;
        let mut handler = |_| {
            calls += 1;
            Ok(())
        };
        let mut log = Events::new(&config, &mut handler);
        log.set_transport_freshness(client.transport_freshness.clone());
        let old_run = log.spell_tables.run_id();
        let exact = Instant::now();
        log.freshness.observe(Some((9, exact)));
        log.reset();
        let new_run = log.spell_tables.run_id();
        log.freshness.observe(Some((10, exact)));
        log.freshness.retire();
        drop(log);
        assert_eq!(calls, 0);
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 4);
        assert_eq!(seen[0].run_id, old_run);
        assert_eq!(seen[1].run_id, old_run);
        assert_eq!(seen[2].run_id, new_run);
        assert!(
            matches!(seen[0].clock, ReceiveClock::Active { session_id: 9, received_at } if received_at == exact)
        );
        assert!(matches!(seen[1].clock, ReceiveClock::Unavailable));
        assert!(
            matches!(seen[2].clock, ReceiveClock::Active { session_id: 10, received_at } if received_at == exact)
        );
        assert!(matches!(seen[3].clock, ReceiveClock::Unavailable));
    }
}
