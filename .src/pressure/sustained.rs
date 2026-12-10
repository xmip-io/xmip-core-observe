//! Working, Stressed and Exhausted, said from pressure sustained across a
//! window, never from depth alone (ADR-0076 clause 2; `runtime-model.md`:
//! *Alerting on queue depth alone reports weather*).
//!
//! A resource is **Fine** while nothing waits for room in it, and
//! **Working** while work waits and it keeps up, whatever its queue holds.
//! It is **Stressed** when, across the window, arrivals outrun completions
//! — what waits never cleared and ends no smaller than it began — and the
//! oldest wait grows: the work waiting longest now has waited the whole
//! window, so nothing ahead of it was served in it. It is **Exhausted**
//! when it is Stressed and at its most: no thread, place or byte left for
//! it to grow into on this node ([`Limits::exhausted_share`]). Severity
//! shades each by how far it is gone: Working and Stressed by how much of
//! its most it holds, Exhausted by how much waits against its most.
//!
//! Nothing that is a fault is said here: a resource whose work waits on a
//! far end, a dependency that is Done or a step over its millisecond is
//! diagnosis's to tell apart (ADR-0076 clause 3; ADR-0041, amendment
//! 2026-12-03), and a node not answering is Done where it is gathered.
//!
//! The readings are kept per resource across the window, at most
//! [`READINGS`] of them however long the window is, and one from before
//! it: the publisher keeps them from one publication to the next, as it
//! keeps `topology::window::Window`, and a clock that steps back starts
//! them over.

use std::collections::{BTreeMap, VecDeque};
use std::time::Duration;

use super::{Limits, Pressure, Unit, said};
use crate::health::Health;

/// The most readings kept of one resource across its window, whatever the
/// window's length: one each sixty-fourth of it, the newest always kept.
pub const READINGS: usize = 64;

/// What a resource's pressure says: its mood, how far into it, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mood {
    pub health: Health,
    /// 0 to 100 (`crate::HealthRecord::severity`).
    pub severity: u8,
    /// The figures it was read from, in words.
    pub evidence: String,
}

/// The readings of each resource across the window, by its scope.
#[derive(Clone, Debug, Default)]
pub struct Sustained {
    limits: Limits,
    series: BTreeMap<String, VecDeque<(i64, Pressure)>>,
}

impl Sustained {
    /// Readings kept across `limits`'s window.
    #[must_use]
    pub fn new(limits: Limits) -> Self {
        Self {
            limits,
            series: BTreeMap::new(),
        }
    }

    /// The window and the share it reads by.
    #[must_use]
    pub const fn limits(&self) -> Limits {
        self.limits
    }

    /// `pressure` of the resource at `scope`, held in `unit`, read at `now`
    /// (Unix nanoseconds): kept, and its mood.
    pub fn read(&mut self, scope: &str, unit: Unit, now: i64, pressure: Pressure) -> Mood {
        let window = nanos(self.limits.window);
        if let Some(series) = self.series.get_mut(scope) {
            keep(series, window, now, pressure);
            return mood(series, unit, self.limits, now);
        }
        // The scope is copied once, the first time it is read, never after.
        let mut series = VecDeque::new();
        keep(&mut series, window, now, pressure);
        let read = mood(&series, unit, self.limits, now);
        self.series.insert(scope.to_owned(), series);
        read
    }
}

/// `pressure` at `now` kept in `series`: in place of the newest where the
/// one before it is not a [`READINGS`]th of the window older, and every
/// reading but one before the window let go of.
fn keep(series: &mut VecDeque<(i64, Pressure)>, window: i64, now: i64, pressure: Pressure) {
    if series.back().is_some_and(|&(at, _)| at > now) {
        series.clear();
    }
    let spacing = window / i64::try_from(READINGS).unwrap_or(i64::MAX);
    let close = series.len() >= 2 && series[series.len() - 2].0 > now.saturating_sub(spacing);
    if close {
        series.pop_back();
    }
    series.push_back((now, pressure));
    let began = now.saturating_sub(window);
    while series.len() > 1 && series[1].0 <= began {
        series.pop_front();
    }
}

/// The mood `series`, oldest first and its newest read at `now`, says of
/// a resource held in `unit`, by `limits`.
#[must_use]
pub fn mood(series: &VecDeque<(i64, Pressure)>, unit: Unit, limits: Limits, now: i64) -> Mood {
    let latest = series.back().map_or_else(Pressure::default, |&(_, at)| at);
    let holds = format!("holds {} of {} {}", latest.held, latest.most, unit.word());
    if latest.waiting == 0 {
        return Mood {
            health: Health::Fine,
            severity: 0,
            evidence: format!("{holds}; nothing waits for room"),
        };
    }
    let longest = said(Duration::from_millis(latest.waited_ms));
    let waits = format!("{} wait for room, the longest {longest}", latest.waiting);
    let Some(began) = sustained(series, limits.window, now) else {
        return Mood {
            health: Health::Working,
            severity: latest.share(),
            evidence: format!("{holds}; {waits}; it keeps up"),
        };
    };
    let across = format!(
        "across the last {}, more arrived than it let go, {} waiting then and {} now, and the \
         longest waited all of it, {longest}",
        said(limits.window),
        began.waiting,
        latest.waiting
    );
    if latest.at_its_most(limits.exhausted_share) {
        let behind = latest.waiting.saturating_mul(100) / latest.most.max(1);
        return Mood {
            health: Health::Exhausted,
            severity: u8::try_from(behind.clamp(1, 100)).unwrap_or(100),
            evidence: format!(
                "at its most, {holds} (from {}%); {across}",
                limits.exhausted_share
            ),
        };
    }
    Mood {
        health: Health::Stressed,
        severity: latest.share(),
        evidence: format!("{holds}; {across}"),
    }
}

/// The reading the window began at, where `series` read `now` is pressure
/// sustained across it: a reading at or before its start, nothing but
/// waiting from there on and no less waiting at its end, and the work
/// waiting longest now waiting since before it began.
fn sustained(series: &VecDeque<(i64, Pressure)>, window: Duration, now: i64) -> Option<Pressure> {
    let began = now.saturating_sub(nanos(window));
    let from = series.iter().rposition(|&(at, _)| at <= began)?;
    let start = series[from].1;
    let latest = series.back()?.1;
    let never_cleared = series.iter().skip(from).all(|(_, at)| at.waiting > 0);
    let outran = latest.waiting >= start.waiting;
    let grew = u128::from(latest.waited_ms) >= window.as_millis();
    (never_cleared && outran && grew).then_some(start)
}

fn nanos(window: Duration) -> i64 {
    i64::try_from(window.as_nanos()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: i64 = 1_000_000_000;

    fn limits() -> Limits {
        Limits {
            window: Duration::from_secs(60),
            exhausted_share: 90,
        }
    }

    fn pressure(held: u64, waiting: u64, waited_ms: u64) -> Pressure {
        Pressure {
            held,
            most: 48,
            waiting,
            waited_ms,
        }
    }

    /// Readings each second from `0` to `seconds`, each `at(second)`.
    fn across(seconds: i64, at: impl Fn(i64) -> Pressure) -> (Sustained, Mood) {
        let mut sustained = Sustained::new(limits());
        let mut last = None;
        for second in 0..=seconds {
            let read = sustained.read("pool/send", Unit::Threads, second * SECOND, at(second));
            last = Some(read);
        }
        (sustained, last.expect("read"))
    }

    #[test]
    fn nothing_waiting_is_fine_whatever_it_holds() {
        let (_, mood) = across(90, |_| pressure(48, 0, 0));
        assert_eq!((mood.health, mood.severity), (Health::Fine, 0));
        assert_eq!(
            mood.evidence,
            "holds 48 of 48 threads; nothing waits for room"
        );
    }

    #[test]
    fn a_deep_queue_that_keeps_up_is_working_never_more() {
        // Four hundred waiting all along, each waited no more than a second:
        // depth alone, the weather.
        let (_, mood) = across(120, |_| pressure(48, 400, 900));
        assert_eq!((mood.health, mood.severity), (Health::Working, 100));
        assert!(mood.evidence.ends_with("it keeps up"), "{}", mood.evidence);
        // A queue that grew and drained inside the window: not sustained.
        let (_, mood) = across(120, |second| {
            let waiting = u64::try_from(second % 50).unwrap_or(0);
            pressure(20, waiting, 1000 * waiting)
        });
        assert_eq!(mood.health, Health::Working);
    }

    #[test]
    fn arrivals_outrunning_completions_with_the_oldest_wait_growing_is_stressed() {
        let growing = |second: i64| {
            let second = u64::try_from(second).unwrap_or(0);
            pressure(30, 2 + second, 1000 * second)
        };
        let (_, mood) = across(59, growing);
        assert_eq!(mood.health, Health::Working, "not a whole window yet");
        let (_, mood) = across(75, growing);
        assert_eq!((mood.health, mood.severity), (Health::Stressed, 62));
        assert!(
            mood.evidence
                .contains("more arrived than it let go, 17 waiting then and 77 now"),
            "{}",
            mood.evidence
        );
        // Shrinking though never cleared: completions overtook arrivals.
        let (_, mood) = across(75, |second| {
            let second = u64::try_from(second).unwrap_or(0);
            pressure(30, 200 - second, 1000 * second)
        });
        assert_eq!(mood.health, Health::Working);
    }

    #[test]
    fn stressed_at_its_most_is_exhausted_shaded_by_what_waits_against_its_most() {
        let (_, mood) = across(75, |second| {
            let second = u64::try_from(second).unwrap_or(0);
            pressure(44, 2 + second, 1000 * second)
        });
        assert_eq!((mood.health, mood.severity), (Health::Exhausted, 100));
        assert!(
            mood.evidence
                .starts_with("at its most, holds 44 of 48 threads (from 90%)")
        );
        let (_, mood) = across(75, |second| {
            let second = u64::try_from(second).unwrap_or(0);
            pressure(48, 2, 1000 * second)
        });
        assert_eq!((mood.health, mood.severity), (Health::Exhausted, 4));
    }

    #[test]
    fn the_readings_are_bounded_and_a_clock_that_steps_back_starts_them_over() {
        let (sustained, _) = across(600, |_| pressure(1, 1, 1));
        let kept = &sustained.series["pool/send"];
        assert!(kept.len() <= READINGS + 2, "{}", kept.len());
        assert!(kept[0].0 <= 540 * SECOND && kept[1].0 > 540 * SECOND);
        let mut sustained = sustained;
        let mood = sustained.read(
            "pool/send",
            Unit::Threads,
            5 * SECOND,
            pressure(1, 1, 61_000),
        );
        assert_eq!(mood.health, Health::Working, "a window begun again");
        assert_eq!(sustained.series["pool/send"].len(), 1);
    }
}
