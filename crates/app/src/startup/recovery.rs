//! Undo what a previous run that died abnormally left behind (a hidden taskbar).
//!
//! There is no watchdog process: if the app is killed hard (Task Manager, power loss) the taskbar stays hidden
//! until the next start, which runs this pass, or until `winshell --restore-taskbar` is run by hand.

use crate::paths;
use winshell_platform::shell::taskbar;

pub fn restore_taskbar() {
  taskbar::recover_leftover(&paths::marker());
}
