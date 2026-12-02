//! Composition root: builds the host, starts each feature in a fixed order and returns the running
//! [`Application`]. A feature that fails to start is logged and skipped; the rest keeps running.

use crate::application::Application;
use crate::features::overlay::{self, Overlay};
use crate::startup::{args::Args, recovery, single_instance};
use crate::{lifecycle, mainwin, paths, topmost};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
use winshell_core::shared::features::{self, Outcome, Startup};
use winshell_platform::log;
use winshell_ui::host::Host;

/// Entry used by `main`: initialize everything, then hand control to the message loop.
pub fn run() {
  if let Some(app) = initialize() {
    app.run();
  }
}

/// Raw `WINSHELL_FAIL_FEATURE` value: names of features to force-fail (manual testing only).
fn forced_features() -> Option<String> {
  std::env::var("WINSHELL_FAIL_FEATURE").ok()
}

/// Starts feature `tag` with `init`; a failure (real or forced) is logged and start-up carries on.
fn report<E: std::fmt::Display>(tag: &'static str, init: impl FnOnce() -> Result<(), E>) {
  let mut startup = Startup::new(forced_features());
  if let Outcome::Failed(why) = startup.run(tag, init) {
    log::line(tag, &format!("failed: {why}"));
  }
}

/// True (and logged) when `WINSHELL_FAIL_FEATURE` forces `tag` to fail before it is created.
fn forced_off(tag: &str) -> bool {
  let off = features::forced(forced_features().as_deref(), tag);
  if off {
    log::line(tag, "failed: forced (WINSHELL_FAIL_FEATURE)");
  }
  off
}

fn initialize() -> Option<Application> {
  let args = Args::parse();
  unsafe {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
  }
  log::init(paths::log());

  if args.restore_taskbar {
    recovery::restore_taskbar();
    return None;
  }

  let (instance, wake) = match single_instance::acquire() {
    single_instance::Role::Secondary => return None,
    single_instance::Role::Primary(m, e) => (m, e),
  };
  log::line("start", &format!("hide_taskbar={}", args.hide_taskbar));

  recovery::restore_taskbar();
  let exit_guard = lifecycle::install_safety_nets();
  unsafe {
    let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
  }

  let host = match Host::new() {
    Ok(h) => h,
    Err(e) => {
      log::line("host", &format!("failed: {e}"));
      return None;
    }
  };

  let main_hwnd = mainwin::create().ok()?;
  single_instance::listen(wake, main_hwnd);
  mainwin::add_tray(main_hwnd);
  if let Some(s) = args.exit_after {
    mainwin::set_exit_timer(main_hwnd, s);
  }

  let overlay = start_overlay(&host, &args);
  start_background_features();
  apply_taskbar_policy(&args);

  Some(Application {
    _exit: exit_guard,
    _instance: instance,
    _overlay: overlay,
    _host: host,
    _main_hwnd: main_hwnd,
  })
}

fn start_overlay(host: &Host, args: &Args) -> Option<Overlay> {
  if args.no_overlay || forced_off("overlay") {
    return None;
  }
  match overlay::create(host) {
    Ok(o) => Some(o),
    Err(e) => {
      log::line("overlay", &format!("failed to create: {e}"));
      None
    }
  }
}

/// Features without a window of their own. Order matters: they hook the window tracker.
fn start_background_features() {
  report("topmost", topmost::init);
}

fn apply_taskbar_policy(args: &Args) {
  if args.hide_taskbar {
    mainwin::set_taskbar_hidden(true);
  }
}
