//! Client scheduling only; simulation steps remain ordered and wall-clock free.
use sim_core::{DaySpan, MAX_DAY, SharedContent, World};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
pub struct Outcome {
    pub world: World,
    pub error: Option<String>,
    pub stopped_for_event: bool,
    /// Why the clock stopped, when no card or letter says so.
    pub reason: Option<String>,
}
pub struct AdvanceJob {
    receiver: Receiver<Outcome>,
    stop: Arc<AtomicBool>,
    pub completed: Arc<AtomicU32>,
    pub requested: DaySpan,
    pub seeking_event: bool,
    pub start_day: u32,
}
impl AdvanceJob {
    pub fn start(
        mut world: World,
        content: impl Into<SharedContent>,
        elapsed: DaySpan,
        stops: impl Into<crate::guidance::comfort::Stops>,
    ) -> Result<Self, String> {
        let content = content.into();
        let days = elapsed.units();
        if world.day.units() > MAX_DAY || days > MAX_DAY.saturating_sub(world.day.units()) {
            return Err("Requested date exceeds the 100-year campaign limit".into());
        }
        if world.content_hash != content.pinned(|| content.hash()) {
            return Err("Campaign content mismatch".into());
        }
        let start_day = world.day.units();
        let mut watch = crate::guidance::comfort::Watch::new(stops.into(), &world);
        let (sender, receiver) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let completed = Arc::new(AtomicU32::new(0));
        let cancel = stop.clone();
        let progress = completed.clone();
        std::thread::spawn(move || {
            let mut stopped_for_event = false;
            // The campaign was validated when it was started or loaded, and every
            // day is checked again here before and after it is simulated.
            let mut proceed = |world: &World| {
                progress.store(world.day.units() - start_day, Ordering::Relaxed);
                stopped_for_event = watch.halts(world);
                !stopped_for_event && !cancel.load(Ordering::Relaxed)
            };
            let error = content.pinned(|| {
                let mut left = days;
                while left > 0 && !cancel.load(Ordering::Relaxed) {
                    // The rules bound one request to ten years.
                    let part = left.min(3650);
                    let from = world.day.units();
                    let mut go = true;
                    if let Err(reason) = world.advance_while(&content, DaySpan::new(part), |w| {
                        go = proceed(w);
                        go
                    }) {
                        return Some(reason);
                    }
                    left -= world.day.units() - from;
                    if !go {
                        break;
                    }
                }
                None
            });
            let _ = sender.send(Outcome {
                world,
                error,
                stopped_for_event,
                reason: watch.reason(),
            });
        });
        Ok(Self {
            receiver,
            stop,
            completed,
            requested: elapsed,
            seeking_event: false,
            start_day,
        })
    }
    pub fn poll(&self) -> Result<Option<Outcome>, String> {
        match self.receiver.try_recv() {
            Ok(outcome) => Ok(Some(outcome)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => {
                Err("Simulation worker ended unexpectedly; active campaign preserved".into())
            }
        }
    }
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
    pub fn is_stopping(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }
}
impl Drop for AdvanceJob {
    fn drop(&mut self) {
        self.stop();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::{Action, Content, CountryId};
    #[test]
    fn important_boundaries_stop_a_long_advance_and_replay_exactly() {
        let c = Content::bundled().unwrap();
        let mut w = World::new(&c, CountryId("GBR".into()), 17).unwrap();
        w.issue(
            &c,
            Action::Enact {
                policy: "energy".into(),
                value: 1,
            },
        )
        .unwrap();
        let job = AdvanceJob::start(w, c.clone(), DaySpan::new(365), true).unwrap();
        let outcome = job
            .receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        assert!(outcome.error.is_none());
        assert!(outcome.world.day.units() <= 14);
        assert!(
            outcome
                .world
                .events
                .iter()
                .any(|e| e.day == outcome.world.day
                    && e.country == outcome.world.player
                    && e.important)
        );
        sim_core::persistence::replay(&outcome.world, &c).unwrap();
    }
    #[test]
    fn worker_matches_the_same_number_of_synchronous_steps() {
        for c in [
            Content::bundled().unwrap(),
            Content::recommended_bundled().unwrap(),
        ] {
            let w = World::new(&c, CountryId("GBR".into()), 6).unwrap();
            let expected_day = w.day.checked_add(DaySpan::new(70)).unwrap();
            let job = AdvanceJob::start(w.clone(), c.clone(), DaySpan::new(70), false).unwrap();
            // This bounds a test harness wait, not simulation performance.
            // CPU rendering checks and other campaigns run concurrently in CI.
            let outcome = job
                .receiver
                .recv_timeout(std::time::Duration::from_secs(60))
                .expect("Background stepping should finish within the harness deadline");
            assert!(outcome.error.is_none(), "{:?}", outcome.error);
            assert!(!outcome.stopped_for_event);
            assert_eq!(outcome.world.day, expected_day);
            let mut sync = w;
            sync.advance(&c, DaySpan::new(70)).unwrap();
            assert_eq!(outcome.world.hash(), sync.hash());
        }
    }
    #[test]
    fn an_important_event_on_the_final_requested_day_still_requests_pause() {
        let mut c = Content::bundled().unwrap();
        c.countries
            .iter_mut()
            .find(|d| d.id.0 == "GBR")
            .unwrap()
            .government
            .consent_days = DaySpan::new(30);
        let seed = (0_u64..100)
            .find(|seed| {
                !sim_core::stable_hash(format!("{seed}:GBR:0:supply-v2").as_bytes())
                    .is_multiple_of(3)
            })
            .unwrap();
        let mut w = World::new(&c, CountryId("GBR".into()), seed).unwrap();
        w.issue(
            &c,
            Action::Enact {
                policy: "energy".into(),
                value: 1,
            },
        )
        .unwrap();
        let job = AdvanceJob::start(w, c, DaySpan::new(30), true).unwrap();
        let result = job
            .receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        assert_eq!(result.world.day.units(), 30);
        assert!(result.stopped_for_event);
    }
    #[test]
    fn later_bookmarks_preserve_elapsed_requests_and_worker_progress() {
        let c =
            Content::from_json(include_str!("../../../data/synthetic-dated-test.json")).unwrap();
        let mut expected = World::new(&c, CountryId("AUR".into()), 17).unwrap();
        let start = expected.day.units();
        assert!(start > 0);
        let elapsed = DaySpan::new(3);
        let job = AdvanceJob::start(expected.clone(), c.clone(), elapsed, false).unwrap();
        assert_eq!(job.start_day, start);
        assert_eq!(job.requested, elapsed);
        let outcome = job
            .receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        assert!(outcome.error.is_none());
        assert_eq!(outcome.world.day.units(), start + elapsed.units());
        assert_eq!(job.completed.load(Ordering::Relaxed), elapsed.units());
        expected.advance(&c, elapsed).unwrap();
        assert_eq!(
            sim_core::persistence::encode(&outcome.world, &c).unwrap(),
            sim_core::persistence::encode(&expected, &c).unwrap()
        );
        assert_eq!(
            outcome.world,
            sim_core::persistence::replay(&outcome.world, &c).unwrap()
        );
    }
    #[test]
    fn cancellation_commits_only_completed_day_boundaries() {
        let c = Content::bundled().unwrap();
        let w = World::new(&c, CountryId("GBR".into()), 6).unwrap();
        let job = AdvanceJob::start(w.clone(), c.clone(), DaySpan::new(1000), false).unwrap();
        job.stop();
        let result = job
            .receiver
            .recv_timeout(std::time::Duration::from_secs(10))
            .unwrap();
        let mut expected = w;
        expected
            .advance(
                &c,
                DaySpan::new(result.world.day.units() - expected.day.units()),
            )
            .unwrap();
        assert!(result.world.day.units() < 1000);
        assert_eq!(result.world.hash(), expected.hash());
    }
}
