//! `IslandSettings` file I/O. Takes a path rather than computing one itself — `winshell-app::paths`
//! owns `%APPDATA%\winshell\island.json`'s location (platform must not depend on app, see `AGENTS.md`'s
//! dependency rules), the same split already used for `winshell_platform::log::init` and
//! `shell::taskbar::hide`'s marker file.

use std::path::Path;

use winshell_core::shared::island::settings::IslandSettings;

/// Loads settings from `path`. A missing file, a file that fails to parse, or any other read error all
/// fall back to `IslandSettings::default()` — never a hard error, so a corrupt or half-written config
/// file never stops the island from showing up. `IslandSettings`'s `#[serde(default)]` on every struct
/// means a partial file (old version, hand-edited) still degrades field-by-field before this ever has to
/// fall back wholesale.
pub fn load(path: &Path) -> IslandSettings {
  std::fs::read_to_string(path)
    .ok()
    .and_then(|text| serde_json::from_str(&text).ok())
    .unwrap_or_default()
}

/// Saves `settings` to `path` as pretty-printed JSON, creating the parent directory if it doesn't exist
/// yet (mirrors `log::init`'s own `create_dir_all` on first write).
pub fn save(path: &Path, settings: &IslandSettings) -> std::io::Result<()> {
  if let Some(dir) = path.parent() {
    std::fs::create_dir_all(dir)?;
  }
  let json = serde_json::to_string_pretty(settings).map_err(std::io::Error::other)?;
  std::fs::write(path, json)
}

#[cfg(test)]
mod tests {
  use super::*;
  use winshell_core::shared::island::settings::{Position, ThemePreset};

  /// A path under the OS temp dir unique to this test process and case, so parallel `cargo test`
  /// threads (and repeat runs) never collide on the same file.
  fn temp_path(case: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("winshell-config-test-{case}-{}.json", std::process::id()))
  }

  #[test]
  fn missing_file_falls_back_to_defaults() {
    let path = temp_path("missing");
    let _ = std::fs::remove_file(&path);
    assert_eq!(load(&path), IslandSettings::default());
  }

  #[test]
  fn corrupt_file_falls_back_to_defaults_instead_of_erroring() {
    let path = temp_path("corrupt");
    std::fs::write(&path, "{ not valid json").expect("write corrupt fixture");
    assert_eq!(load(&path), IslandSettings::default());
    let _ = std::fs::remove_file(&path);
  }

  #[test]
  fn save_then_load_round_trips_non_default_values() {
    let path = temp_path("roundtrip");
    let mut settings = IslandSettings::default();
    settings.appearance.position = Position::BottomRight;
    settings.theme_preset = ThemePreset::Plum;
    settings.pill_opacity = 60;
    save(&path, &settings).expect("save");
    assert_eq!(load(&path), settings);
    let _ = std::fs::remove_file(&path);
  }

  #[test]
  fn save_creates_a_missing_parent_directory() {
    let dir = std::env::temp_dir().join(format!("winshell-config-test-newdir-{}", std::process::id()));
    let path = dir.join("island.json");
    let _ = std::fs::remove_dir_all(&dir);
    save(&path, &IslandSettings::default()).expect("save into a not-yet-existing directory");
    assert_eq!(load(&path), IslandSettings::default());
    let _ = std::fs::remove_dir_all(&dir);
  }
}
