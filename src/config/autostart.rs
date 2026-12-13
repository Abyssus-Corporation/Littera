//! Starting at login, windowless: a LaunchAgent on macOS, the Run key on Windows.

use std::{env, io};

/// The flag a login start is given.
pub const BACKGROUND_FLAG: &str = "--background";

/// Given to the copy started by an update, which waits for the old one to exit.
#[cfg(target_os = "windows")]
pub const UPDATED_FLAG: &str = "--updated";

/// Whether this build can run in the background. On macOS notifications and login
/// items need the app bundle; on Windows a development build stays out of the login items.
pub fn available() -> bool {
    if cfg!(target_os = "macos") {
        env::current_exe().is_ok_and(|exe| exe.to_string_lossy().contains(".app/Contents/MacOS/"))
    } else {
        cfg!(all(target_os = "windows", not(debug_assertions)))
    }
}

#[cfg(target_os = "macos")]
pub fn set(enabled: bool) -> io::Result<()> {
    use std::{fs, path::PathBuf};

    let home = env::var_os("HOME").ok_or_else(|| io::Error::other("no home directory"))?;
    let path = PathBuf::from(home).join("Library/LaunchAgents/com.abyssus.littera.plist");
    if !enabled {
        return match fs::remove_file(path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        };
    }
    let exe = env::current_exe()?
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;");
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.abyssus.littera</string>
  <key>ProgramArguments</key>
  <array><string>{exe}</string><string>{BACKGROUND_FLAG}</string></array>
  <key>RunAtLoad</key><true/>
  <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
"#
    );
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    fs::write(path, plist)
}

#[cfg(target_os = "windows")]
pub fn set(enabled: bool) -> io::Result<()> {
    use windows_registry::CURRENT_USER;

    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let key = CURRENT_USER.create(KEY).map_err(io::Error::other)?;
    if enabled {
        let command = format!("\"{}\" {BACKGROUND_FLAG}", env::current_exe()?.display());
        key.set_string("Littera", &command)
            .map_err(io::Error::other)
    } else {
        // Fails when there is nothing to remove, which is fine.
        let _ = key.remove_value("Littera");
        Ok(())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn set(_enabled: bool) -> io::Result<()> {
    Ok(())
}
