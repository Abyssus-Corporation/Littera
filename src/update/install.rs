//! Swapping the installed app for a downloaded one, and starting it again.

use std::{env, fs, io, path::PathBuf, process::Command};

/// Puts the release in `archive` where this copy is installed. The running process
/// keeps working until it is restarted.
#[cfg(not(target_os = "windows"))]
pub fn apply(archive: &[u8]) -> io::Result<()> {
    let app = bundle()?;
    let dir = app
        .parent()
        .ok_or_else(|| io::Error::other("the app has no folder"))?;
    // Beside the app, so the swap is a rename.
    let staging = dir.join(format!(".littera-update-{}", std::process::id()));
    fs::create_dir_all(&staging)?;
    let result = swap(archive, &app, &staging);
    let _ = fs::remove_dir_all(&staging);
    result
}

#[cfg(not(target_os = "windows"))]
fn swap(archive: &[u8], app: &std::path::Path, staging: &std::path::Path) -> io::Result<()> {
    let zip = staging.join("update.zip");
    fs::write(&zip, archive)?;
    let status = Command::new("/usr/bin/ditto")
        .args(["-x", "-k"])
        .args([&zip, &staging.to_path_buf()])
        .status()?;
    let fresh = staging.join("Littera.app");
    if !status.success() || !fresh.join("Contents/MacOS/Littera").is_file() {
        return Err(io::Error::other("the archive has no Littera.app"));
    }
    let previous = staging.join("previous");
    fs::rename(app, &previous)?;
    fs::rename(&fresh, app).inspect_err(|_| {
        let _ = fs::rename(&previous, app);
    })
}

/// The `.app` this executable sits in.
#[cfg(not(target_os = "windows"))]
fn bundle() -> io::Result<PathBuf> {
    env::current_exe()?
        .ancestors()
        .nth(3)
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"))
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::other("not running from an app bundle"))
}

#[cfg(target_os = "windows")]
pub fn apply(archive: &[u8]) -> io::Result<()> {
    use std::io::Read;

    let mut zip =
        zip::ZipArchive::new(io::Cursor::new(archive)).map_err(io::Error::other)?;
    let mut bytes = Vec::new();
    zip.by_name("littera.exe")
        .map_err(io::Error::other)?
        .read_to_end(&mut bytes)?;

    let exe = env::current_exe()?;
    // Windows lets a running executable be renamed, not overwritten.
    let old = old_executable(&exe);
    let _ = fs::remove_file(&old);
    fs::rename(&exe, &old)?;
    fs::write(&exe, bytes).inspect_err(|_| {
        let _ = fs::rename(&old, &exe);
    })
}

#[cfg(target_os = "windows")]
fn old_executable(exe: &std::path::Path) -> PathBuf {
    exe.with_extension("old.exe")
}

/// Starts the installed version once this process is gone; the caller then quits.
pub fn relaunch() -> io::Result<()> {
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("/bin/sh")
            .args([
                "-c",
                r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; exec open "$1""#,
            ])
            .arg(std::process::id().to_string())
            .arg(bundle()?)
            .spawn()?;
    }
    #[cfg(target_os = "windows")]
    {
        let exe = env::current_exe()?;
        // Once renamed, `current_exe` names the old file.
        let exe = match exe.to_string_lossy().strip_suffix(".old.exe") {
            Some(stem) => PathBuf::from(format!("{stem}.exe")),
            None => exe,
        };
        Command::new(exe)
            .arg(crate::config::autostart::UPDATED_FLAG)
            .spawn()?;
    }
    Ok(())
}
