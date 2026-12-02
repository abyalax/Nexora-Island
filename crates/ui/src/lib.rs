//! UI: the composition host that renders into Win32 windows.
//!
//! Deliberately tiny: `Host` owns the `Compositor` + dispatcher queue and `attach` binds a visual tree to
//! an `HWND`. Components, themes and effects are left to the application you build on top.

pub mod host;
