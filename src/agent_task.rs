//! Shared agent-task lifecycle state bridging DSH / MCP tools (such as Linux app launching)
//! with the desktop avatar animation and HUD overlay pipeline.

use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// High-level assistant mode while thinking or working on a user request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskMode {
    #[default]
    Chat,
    Task,
    Code,
}

/// Current phase of the assistant's task lifecycle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AgentTaskPhase {
    #[default]
    Idle,
    /// Microphone / wake-word listening is active.
    Listening {
        transcript: Option<String>,
    },
    /// Model is reasoning or composing a reply.
    Thinking {
        mode: TaskMode,
    },
    /// Linux desktop launcher is starting an application.
    LaunchingApp {
        app_id: String,
        app_name: String,
    },
    /// Any other DSH / MCP tool or external agent action is running.
    RunningTool {
        tool: String,
        label: String,
    },
    /// Short-lived completion pulse (auto-expires back to `Idle`).
    Succeeded {
        label: String,
    },
    /// Short-lived failure pulse (auto-expires back to `Idle`).
    Failed {
        label: String,
        reason: String,
    },
}

impl AgentTaskPhase {
    pub fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }

    pub fn is_transient(&self) -> bool {
        matches!(self, Self::Succeeded { .. } | Self::Failed { .. })
    }
}

/// Immutable snapshot consumed each frame by `rig::task_anim` (pose + overlay).
#[derive(Clone, Debug)]
pub struct AgentTaskSnapshot {
    pub phase: AgentTaskPhase,
    /// Elapsed time in seconds since the current phase started.
    pub elapsed_sec: f32,
    /// Monotonic counter incremented on every phase transition.
    pub generation: u64,
}

impl Default for AgentTaskSnapshot {
    fn default() -> Self {
        Self {
            phase: AgentTaskPhase::Idle,
            elapsed_sec: 0.0,
            generation: 0,
        }
    }
}

/// How long `Succeeded` / `Failed` feedback remains visible before returning to `Idle`.
pub const TRANSIENT_TTL: Duration = Duration::from_millis(2800);

struct Inner {
    phase: AgentTaskPhase,
    started: Instant,
    generation: u64,
}

impl Inner {
    fn new() -> Self {
        Self {
            phase: AgentTaskPhase::Idle,
            started: Instant::now(),
            generation: 0,
        }
    }

    fn set(&mut self, phase: AgentTaskPhase) {
        self.phase = phase;
        self.started = Instant::now();
        self.generation = self.generation.wrapping_add(1);
    }
}

/// Thread-safe hub for publishing and reading the active agent task phase.
pub struct AgentTaskHub {
    inner: Mutex<Inner>,
}

impl AgentTaskHub {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(Inner::new()),
        }
    }

    pub fn set_phase(&self, phase: AgentTaskPhase) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.set(phase);
        }
    }

    pub fn clear(&self) {
        self.set_phase(AgentTaskPhase::Idle);
    }

    pub fn begin_app_launch(&self, app_id: impl Into<String>, app_name: impl Into<String>) {
        self.set_phase(AgentTaskPhase::LaunchingApp {
            app_id: app_id.into(),
            app_name: app_name.into(),
        });
    }

    pub fn finish_app_launch(&self, app_name: impl Into<String>, ok: bool, reason: Option<String>) {
        let label = app_name.into();
        if ok {
            self.set_phase(AgentTaskPhase::Succeeded { label });
        } else {
            self.set_phase(AgentTaskPhase::Failed {
                label,
                reason: reason.unwrap_or_else(|| "launch failed".into()),
            });
        }
    }

    pub fn begin_tool(&self, tool: impl Into<String>, label: impl Into<String>) {
        self.set_phase(AgentTaskPhase::RunningTool {
            tool: tool.into(),
            label: label.into(),
        });
    }

    pub fn finish_tool(&self, label: impl Into<String>, ok: bool, reason: Option<String>) {
        let label = label.into();
        if ok {
            self.set_phase(AgentTaskPhase::Succeeded { label });
        } else {
            self.set_phase(AgentTaskPhase::Failed {
                label,
                reason: reason.unwrap_or_else(|| "tool failed".into()),
            });
        }
    }

    /// Returns the current snapshot, automatically expiring transient `Succeeded`/`Failed`
    /// phases back to `Idle` once `TRANSIENT_TTL` elapses.
    pub fn snapshot(&self) -> AgentTaskSnapshot {
        let Ok(mut guard) = self.inner.lock() else {
            return AgentTaskSnapshot::default();
        };
        let elapsed = guard.started.elapsed();
        if guard.phase.is_transient() && elapsed >= TRANSIENT_TTL {
            guard.set(AgentTaskPhase::Idle);
            return AgentTaskSnapshot {
                phase: AgentTaskPhase::Idle,
                elapsed_sec: 0.0,
                generation: guard.generation,
            };
        }
        AgentTaskSnapshot {
            phase: guard.phase.clone(),
            elapsed_sec: elapsed.as_secs_f32(),
            generation: guard.generation,
        }
    }
}

impl Default for AgentTaskHub {
    fn default() -> Self {
        Self::new()
    }
}

static GLOBAL_HUB: OnceLock<AgentTaskHub> = OnceLock::new();

/// Process-wide task hub shared between DSH/MCP tool handlers and the desktop render loop.
pub fn hub() -> &'static AgentTaskHub {
    GLOBAL_HUB.get_or_init(AgentTaskHub::new)
}
