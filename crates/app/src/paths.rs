use std::path::PathBuf;

const CONFIG_ENV: &str = "WINSHELL_CONFIG_DIR";

/// `%APPDATA%\winshell`, or the directory in `WINSHELL_CONFIG_DIR` (handy for running a second copy in tests).
pub fn config_dir() -> PathBuf {
  if let Some(d) = std::env::var_os(CONFIG_ENV) {
    return PathBuf::from(d);
  }
  let base = std::env::var_os("APPDATA")
    .map(PathBuf::from)
    .unwrap_or_else(std::env::temp_dir);
  base.join("winshell")
}

/// Per-config-dir suffix for process-wide names (mutexes, events), so two copies started with different
/// `WINSHELL_CONFIG_DIR` values do not collide.
pub fn instance_suffix() -> String {
  match std::env::var(CONFIG_ENV) {
    Ok(d) if !d.is_empty() => {
      let mut h = 0xcbf29ce484222325u64;
      for b in d.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
      }
      format!("_{h:016x}")
    }
    _ => String::new(),
  }
}

/// Marker file written while the Windows taskbar is hidden; its presence at start-up means a previous run died
/// before restoring it.
pub fn marker() -> PathBuf {
  config_dir().join("taskbar_hidden.flag")
}

pub fn log() -> PathBuf {
  config_dir().join("winshell.log")
}
