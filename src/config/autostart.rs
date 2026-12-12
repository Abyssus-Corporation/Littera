//! Starting at login, windowless: a LaunchAgent on macOS, the Run key on Windows.

use std::{env, io};

/// The flag a login start is given.
pub const BACKGROUND_FLAG: &str = "--background";

/// Whether this build can run in the background. On macOS notifications and login
/// items need the app bundle.
pub fn available() -> bool {
    if cfg!(target_os = "macos") {
        env::current_exe().is_ok_and(|exe| exe.to_string_lossy().contains(".app/Contents/MacOS/"))
    } else {
        cfg!(target_os = "windows")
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
    use std::process::Command;

    const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let mut reg = Command::new("reg");
    if enabled {
        let command = format!("\"{}\" {BACKGROUND_FLAG}", env::current_exe()?.display());
        reg.args([
            "add", KEY, "/v", "Littera", "/t", "REG_SZ", "/d", &command, "/f",
        ]);
    } else {
        reg.args(["delete", KEY, "/v", "Littera", "/f"]);
    }
    let status = reg.status()?;
    // Deleting a value that is not there fails, which is fine.
    if enabled && !status.success() {
        return Err(io::Error::other("could not write the registry"));
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn set(_enabled: bool) -> io::Result<()> {
    Ok(())
}
