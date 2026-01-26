use anyhow::{Result, Context};
use std::process::Command;

#[derive(Debug, Clone, PartialEq)]
pub enum WsaStatus {
    NotInstalled,
    Stopped,
    Running,
    Unknown(String),
}

pub fn check_status() -> Result<WsaStatus> {
    // If not windows, return NotInstalled for now (safe fallback)
    if !cfg!(target_os = "windows") {
        return Ok(WsaStatus::NotInstalled);
    }

    let output = Command::new("powershell")
        .args(&[
            "-NoProfile",
            "-Command",
            "Get-AppxPackage *WindowsSubsystemForAndroid* | Select-Object -ExpandProperty Status",
        ])
        .output();

    match output {
        Ok(out) => {
            if !out.status.success() {
                return Ok(WsaStatus::NotInstalled);
            }

            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            
            if stdout.is_empty() {
                 let name_check = Command::new("powershell")
                    .args(&[
                        "-NoProfile",
                        "-Command",
                        "Get-AppxPackage *WindowsSubsystemForAndroid*",
                    ])
                    .output()
                    .context("Failed to execute PowerShell command for name check")?;
                 
                 if String::from_utf8_lossy(&name_check.stdout).trim().is_empty() {
                     return Ok(WsaStatus::NotInstalled);
                 }
            }

            let task_output = Command::new("tasklist")
                .args(&["/FI", "IMAGENAME eq WsaClient.exe", "/NH"])
                .output();

            match task_output {
                Ok(task_out) => {
                    let task_stdout = String::from_utf8_lossy(&task_out.stdout);
                    if task_stdout.contains("WsaClient.exe") {
                        Ok(WsaStatus::Running)
                    } else {
                        Ok(WsaStatus::Stopped)
                    }
                }
                Err(_) => {
                    Ok(WsaStatus::Stopped)
                }
            }
        }
        Err(e) => {
            Err(anyhow::anyhow!("Failed to run PowerShell: {}", e))
        }
    }
}
