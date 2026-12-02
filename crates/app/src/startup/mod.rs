//! Process start-up concerns that run before any feature exists: command-line flags,
//! single-instance arbitration and leftover-state recovery.

pub mod args;
pub mod recovery;
pub mod single_instance;
