//! The desktop app's logger: `craft_platform::logs` with VectorZ's file names.
//!
//! `log::` records go to standard error and to `<settings dir>/logs/vectorz.log`, next to the
//! preferences (`prefs_path` in `main.rs`). Each start moves the previous log to
//! `vectorz.1.log` (and that one to `.2`). A start while another instance still writes
//! `vectorz.log` writes `vectorz-<pid>.log` instead and leaves the others alone. Runs
//! without preferences (`VECTORZ_NO_PREFS`) log to standard error only.
//!
//! A panic on any thread is logged as an error, `VectorZ internal error: <message> (at
//! <file>:<line>, thread <name>)`, and once the log file is attached its backtrace is appended to
//! `crash-<days since 1970>.log` in the same folder (`craft_platform::logs::crash`). A panic with the
//! message, place and thread of the last one logged is logged again only when a minute has passed or
//! a new day's crash log starts. The Windows release build has no standard error, so these files are
//! the only record of a crash there. The next launch reports the entries it finds (`crash_notice`).
//!
//! Levels: `info` for VectorZ's own crates, `warn` for everything else. `RUST_LOG` replaces that
//! with env_logger-style directives: `debug`, `warn,vectorz_render=trace`, `wgpu_core=info`. A
//! directive ending in `*` matches every target that starts with it (`vectorz*=debug`).
//!
//! This is the desktop app's logger only. `vectorz-cli mcp` installs its own
//! (`vectorz_mcp::logging`, MCP `notifications/message`); the two never share a process.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use craft::platform::logs::{self, AppLogger, LogNames, crash};

pub use craft::platform::logs::timestamp;

/// VectorZ's log file names: `vectorz.log`, `vectorz.1.log`, and the filter
/// `warn,vectorz*=info` when `RUST_LOG` is unset or blank.
pub const NAMES: LogNames = LogNames::new("vectorz");

/// The logger [`install`] installed, for [`installed`].
static INSTALLED: OnceLock<&'static AppLogger> = OnceLock::new();

/// The name panics are logged under: `VectorZ internal error: …`.
const APP: &str = "VectorZ";

/// Install the logger and the panic hook that logs each panic; `None` when another logger was
/// installed first. Call [`attach`] once the settings directory is known, or
/// [`AppLogger::stderr_only`] when there is none. The hook goes in before `gpu::watch_panics`,
/// which calls it after its own check.
pub fn install() -> Option<&'static AppLogger> {
    crash::install(APP, vectorz_ui_egui::os_window::version(), None);
    let logger = logs::install(NAMES)?;
    let _ = INSTALLED.set(logger);
    Some(logger)
}

/// Attach `logger`'s file in `dir` ([`AppLogger::attach_dir`]), and from then on append each
/// panic's backtrace to `crash-<day>.log` in `dir`. Returns the log file's path.
pub fn attach(logger: &AppLogger, dir: &Path) -> Result<PathBuf, String> {
    let path = logger.attach_dir(dir)?;
    crash::install(APP, vectorz_ui_egui::os_window::version(), Some(dir.to_path_buf()));
    Ok(path)
}

/// The logger [`install`] installed, if any.
#[cfg(feature = "wgpu")]
pub fn installed() -> Option<&'static AppLogger> {
    INSTALLED.get().copied()
}

/// Before the app starts again in this one's place (`gpu::restart`): the new instance moves this
/// run's log to `vectorz.1.log` instead of writing `vectorz-<pid>.log` beside it, which on
/// Windows, where it starts beside this one, it would otherwise do.
#[cfg(feature = "wgpu")]
pub(crate) fn hand_over_from(logger: &AppLogger) {
    logger.hand_over();
}

/// Starting the app again after [`hand_over_from`] failed: lock `vectorz.log` again, so the
/// next start writes `vectorz-<pid>.log` instead of moving this run's live log away.
#[cfg(feature = "wgpu")]
pub(crate) fn take_back_from(logger: &AppLogger) {
    if !logger.take_back() {
        log::warn!("another instance took the log over; the next start moves this run's log to vectorz.1.log");
    }
}

#[cfg(test)]
mod tests;
