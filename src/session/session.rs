use std::time::Duration;

use crate::config::zones::Zone;
use crate::session::timer::{Timer, TimerBuilder};

// ------------------------------------------------------------------ //
//  CompletedRun
// ------------------------------------------------------------------ //

/// A snapshot of a single completed run.
#[derive(Debug, Clone)]
pub struct CompletedRun {
    pub run_number: u32,
    pub elapsed: Duration,
}

// ------------------------------------------------------------------ //
//  SessionState
// ------------------------------------------------------------------ //

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionState {
    /// Waiting for the first `next` press
    Idle,
    /// Actively running
    Running,
    /// Paused mid-run
    Paused,
}

// ------------------------------------------------------------------ //
//  Session
// ------------------------------------------------------------------ //

pub struct Session {
    pub zone: Zone,
    /// Counts completed runs
    pub run_count: u32,
    /// Tracks time for the current run only
    pub run_timer: Timer,
    /// Tracks total session time across all runs
    pub session_timer: Timer,
    /// All completed runs this session
    pub completed_runs: Vec<CompletedRun>,
    pub state: SessionState,
}

impl Session {
    pub fn builder() -> SessionBuilder {
        SessionBuilder::new()
    }

    // ------------------------------------------------------------------ //
    //  Keybind handlers
    // ------------------------------------------------------------------ //

    /// Called when the user presses `next`.
    /// - If idle: starts the session (first run begins)
    /// - If running: concludes the current run, starts the next
    /// - If paused: resumes, concludes the current run, starts the next
    ///
    /// Returns the `CompletedRun` if a run was concluded, or `None` if
    /// this was the very first press (no run to conclude yet).
    pub fn next(&mut self) -> Option<CompletedRun> {
        match self.state {
            SessionState::Idle => {
                self.run_timer = TimerBuilder::new().running().build();
                self.session_timer = TimerBuilder::new().running().build();
                self.state = SessionState::Running;
                None
            }
            SessionState::Paused => {
                // Resume both timers before concluding
                self.run_timer.resume();
                self.session_timer.resume();
                self.state = SessionState::Running;
                Some(self.conclude_run())
            }
            SessionState::Running => {
                Some(self.conclude_run())
            }
        }
    }

    /// Called when the user presses `pause`.
    /// Toggles between `Running` and `Paused`.
    /// No-op if the session is still `Idle`.
    pub fn toggle_pause(&mut self) {
        match self.state {
            SessionState::Idle => {}
            SessionState::Running => {
                self.run_timer.pause();
                self.session_timer.pause();
                self.state = SessionState::Paused;
            }
            SessionState::Paused => {
                self.run_timer.resume();
                self.session_timer.resume();
                self.state = SessionState::Running;
            }
        }
    }

    // ------------------------------------------------------------------ //
    //  Stats helpers
    // ------------------------------------------------------------------ //

    /// Rolling average over all completed runs.
    pub fn average(&self) -> Option<Duration> {
        if self.completed_runs.is_empty() {
            return None;
        }
        let total: Duration = self.completed_runs.iter().map(|r| r.elapsed).sum();
        Some(total / self.completed_runs.len() as u32)
    }

    /// Best (shortest) completed run.
    pub fn best(&self) -> Option<Duration> {
        self.completed_runs.iter().map(|r| r.elapsed).min()
    }

    /// Worst (longest) completed run.
    pub fn worst(&self) -> Option<Duration> {
        self.completed_runs.iter().map(|r| r.elapsed).max()
    }

    /// Current run timer elapsed. Returns zero if idle.
    pub fn current_run_elapsed(&self) -> Duration {
        self.run_timer.elapsed()
    }

    /// Total session timer elapsed. Returns zero if idle.
    pub fn session_elapsed(&self) -> Duration {
        self.session_timer.elapsed()
    }

    // ------------------------------------------------------------------ //
    //  Internal
    // ------------------------------------------------------------------ //

    /// Snapshots the current run, stores it, increments the counter,
    /// and resets the run timer for the next run.
    fn conclude_run(&mut self) -> CompletedRun {
        self.run_count += 1;
        let elapsed = self.run_timer.snapshot_and_reset();
        let completed = CompletedRun {
            run_number: self.run_count,
            elapsed,
        };
        self.completed_runs.push(completed.clone());
        completed
    }
}

// ------------------------------------------------------------------ //
//  Session Builder
// ------------------------------------------------------------------ //

#[derive(Debug, Default)]
pub struct SessionBuilder {
    zone: Option<Zone>,
}

impl SessionBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn zone(mut self, zone: Zone) -> Self {
        self.zone = Some(zone);
        self
    }

    pub fn build(self) -> Result<Session, String> {
        let zone = self.zone.ok_or_else(|| "Session requires a zone".to_string())?;

        Ok(Session {
            zone,
            run_count: 0,
            run_timer: TimerBuilder::new().build(),
            session_timer: TimerBuilder::new().build(),
            completed_runs: Vec::new(),
            state: SessionState::Idle,
        })
    }
}
