use anyhow::{Result, Context, anyhow};
use std::process::Command;
use std::path::Path;

pub fn is_adb_available() -> bool {
    Command::new("adb")
        .arg("version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn install_apk(apk_path: &Path) -> Result<String> {
    if !apk_path.exists() {
        return Err(anyhow!("APK file not found at {:?}", apk_path));
    }

    let _ = connect_wsa(); 

    let output = Command::new("adb")
        .arg("install")
        .arg("-r") 
        .arg(apk_path)
        .output()
        .context("Failed to execute adb install")?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if !output.status.success() || stdout.contains("Failure") {
        return Err(anyhow!("ADB Install Failed: {}\nStderr: {}", stdout, stderr));
    }

    Ok(stdout)
}

pub fn connect_wsa() -> Result<()> {
    let output = Command::new("adb")
        .args(&["connect", "127.0.0.1:58526"])
        .output()
        .context("Failed to execute adb connect")?;
        
    if !output.status.success() {
         return Err(anyhow!("Failed to connect to WSA ADB"));
    }
    Ok(())
}
