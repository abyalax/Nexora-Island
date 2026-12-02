/// Command-line flags.
pub struct Args {
  /// Hide the Windows taskbar right after start-up (restored on every exit path).
  pub hide_taskbar: bool,
  /// Do not create the example overlay window.
  pub no_overlay: bool,
  /// Only undo a taskbar left hidden by a crashed run, then exit.
  pub restore_taskbar: bool,
  /// Quit by itself after this many seconds (smoke tests).
  pub exit_after: Option<u32>,
}

impl Args {
  pub fn parse() -> Args {
    let v: Vec<String> = std::env::args().skip(1).collect();
    let has = |name: &str| v.iter().any(|a| a == name);
    Args {
      hide_taskbar: has("--hide-taskbar"),
      no_overlay: has("--no-overlay"),
      restore_taskbar: has("--restore-taskbar"),
      exit_after: v
        .iter()
        .position(|a| a == "--exit-after")
        .and_then(|i| v.get(i + 1))
        .and_then(|s| s.parse().ok()),
    }
  }
}
