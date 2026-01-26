use anyhow::{anyhow, Context, Result};
use directories::BaseDirs;
use std::fs;
use std::path::{Path, PathBuf};

const VHDX_NAME: &str = "userdata.vhdx";
const WSA_RELATIVE_PATH: [&str; 3] = [
    "Packages",
    "MicrosoftCorporationII.WindowsSubsystemForAndroid_8wekyb3d8bbwe",
    "LocalCache",
];

fn get_wsa_userdata_path() -> Result<PathBuf> {
    let base_dirs = BaseDirs::new().ok_or_else(|| anyhow!("Could not determine base directories"))?;
    let mut path = base_dirs.data_local_dir().to_path_buf();
    
    for part in WSA_RELATIVE_PATH {
        path.push(part);
    }
    path.push(VHDX_NAME);

    Ok(path)
}

pub fn check_userdata_exists() -> bool {
    if let Ok(path) = get_wsa_userdata_path() {
        path.exists()
    } else {
        false
    }
}

pub fn backup_userdata(target_dir: &Path) -> Result<PathBuf> {
    let source_path = get_wsa_userdata_path().context("Failed to resolve WSA userdata path")?;
    
    if !source_path.exists() {
        return Err(anyhow!("WSA userdata file not found at {:?}", source_path));
    }

    if !target_dir.exists() {
        fs::create_dir_all(target_dir).context("Failed to create backup directory")?;
    }

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S");
    let target_filename = format!("userdata_backup_{}.vhdx", timestamp);
    let target_path = target_dir.join(&target_filename);

    fs::copy(&source_path, &target_path)
        .with_context(|| format!("Failed to copy userdata from {:?} to {:?}", source_path, target_path))?;

    Ok(target_path)
}

pub fn restore_userdata(backup_file: &Path) -> Result<()> {
    if !backup_file.exists() {
        return Err(anyhow!("Backup file not found at {:?}", backup_file));
    }

    let target_path = get_wsa_userdata_path().context("Failed to resolve WSA userdata path")?;
    
    if let Some(parent) = target_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent).context("Failed to create WSA LocalCache directory")?;
        }
    }

    fs::copy(backup_file, &target_path)
        .with_context(|| format!("Failed to restore userdata from {:?} to {:?}", backup_file, target_path))?;

    Ok(())
}
