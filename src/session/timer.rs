use std::time::{Duration, Instant};

// ------------------------------------------------------------------ //
//  Timer
// ------------------------------------------------------------------ //

/// Tracks elapsed time with pause/resume support.
/// Does not use any threads or async — it is purely computed on demand
/// via `elapsed()`.
#[derive(Debug, Clone)]
pub struct Timer {
    /// Total duration accumulated across all previous running intervals
    accumulated: Duration,
    /// The `Instant` the timer was last resumed, or `None` if paused
    started_at: Option<Instant>,
}

impl Timer {
    pub fn builder() -> TimerBuilder {
        TimerBuilder::new()
    }

    /// Returns the total elapsed duration, including the current running
    /// interval if the timer is not paused.
    pub fn elapsed(&self) -> Duration {
        match self.started_at {
            Some(started_at) => self.accumulated + started_at.elapsed(),
            None => self.accumulated,
        }
    }

    /// Returns true if the timer is currently running.
    pub fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    /// Returns true if the timer is currently paused.
    pub fn is_paused(&self) -> bool {
        !self.is_running()
    }

    /// Starts or resumes the timer. No-op if already running.
    pub fn resume(&mut self) {
        if self.started_at.is_none() {
            self.started_at = Some(Instant::now());
        }
    }

    /// Pauses the timer, accumulating elapsed time. No-op if already paused.
    pub fn pause(&mut self) {
        if let Some(started_at) = self.started_at.take() {
            self.accumulated += started_at.elapsed();
        }
    }

    /// Resets the timer to zero in a paused state.
    pub fn reset(&mut self) {
        self.accumulated = Duration::ZERO;
        self.started_at = None;
    }

    /// Snapshots the current elapsed duration and resets the timer,
    /// leaving it in the same running/paused state it was in before.
    /// Used when concluding a run and immediately starting the next.
    pub fn snapshot_and_reset(&mut self) -> Duration {
        let elapsed = self.elapsed();
        let was_running = self.is_running();
        self.reset();
        if was_running {
            self.resume();
        }
        elapsed
    }
}

// ------------------------------------------------------------------ //
//  Timer Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]
pub struct TimerBuilder {
    /// If true the timer starts running immediately on build
    running: bool,
}

impl TimerBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// The timer will start running as soon as it is built.
    pub fn running(mut self) -> Self {
        self.running = true;
        self
    }

    pub fn build(self) -> Timer {
        let started_at = if self.running {
            Some(Instant::now())
        } else {
            None
        };

        Timer {
            accumulated: Duration::ZERO,
            started_at,
        }
    }
}
