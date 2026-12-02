//! Core: domain models and rules with **no UI and no OS dependencies**.
//!
//! Put pure logic here (state machines, layout math, settings schemas) so it can be unit-tested on any
//! platform. Anything that touches Win32/COM/WinRT belongs in `winshell-platform`.

pub mod shared;
