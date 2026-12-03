//! Platform: everything that talks to Windows (Win32, shell, hooks, registry).
//!
//! Each module owns one OS capability; features in `winshell-app` compose them.

pub mod battery;
pub mod config;
pub mod input;
pub mod keys;
pub mod locale;
pub mod log;
pub mod monitors;
pub mod process;
pub mod shell;
pub mod startup;
pub mod wins;
