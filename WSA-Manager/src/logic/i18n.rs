use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Language {
    EnUs,
    ZhCn,
}

impl Default for Language {
    fn default() -> Self {
        Language::EnUs
    }
}

pub static CURRENT_LOCALE: OnceLock<Language> = OnceLock::new();

pub fn set_locale(lang: Language) {
    let _ = CURRENT_LOCALE.set(lang);
}

pub fn get_text(key: &str) -> String {
    let lang = CURRENT_LOCALE.get().copied().unwrap_or(Language::EnUs);
    translate(lang, key)
}

pub fn translate(lang: Language, key: &str) -> String {
    let dict = get_dictionary(lang);
    dict.get(key).map(|s| s.to_string()).unwrap_or_else(|| key.to_string())
}

fn get_dictionary(lang: Language) -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    match lang {
        Language::EnUs => {
            map.insert("app_title", "WSA Manager");
            map.insert("status_installed", "Installed");
            map.insert("status_not_installed", "Not Installed");
            map.insert("status_running", "Running");
            map.insert("status_stopped", "Stopped");
            map.insert("tab_dashboard", "Dashboard");
            map.insert("tab_install", "Install/Update");
            map.insert("tab_sideload", "Sideload APK");
            map.insert("tab_backup", "Backup/Restore");
            map.insert("btn_check_update", "Check for Updates");
            map.insert("btn_install", "Install");
            map.insert("btn_backup", "Backup User Data");
            map.insert("btn_restore", "Restore User Data");
            map.insert("btn_select_file", "Select APK File");
            map.insert("btn_install_apk", "Install APK");
            map.insert("msg_latest_version", "Latest Version:");
            map.insert("msg_current_version", "Current Version:");
            map.insert("error_title", "Error");
            map.insert("success_title", "Success");
        },
        Language::ZhCn => {
            map.insert("app_title", "WSA 管理器");
            map.insert("status_installed", "已安装");
            map.insert("status_not_installed", "未安装");
            map.insert("status_running", "运行中");
            map.insert("status_stopped", "已停止");
            map.insert("tab_dashboard", "仪表盘");
            map.insert("tab_install", "安装/更新");
            map.insert("tab_sideload", "APK 侧载");
            map.insert("tab_backup", "备份/恢复");
            map.insert("btn_check_update", "检查更新");
            map.insert("btn_install", "安装");
            map.insert("btn_backup", "备份数据");
            map.insert("btn_restore", "恢复数据");
            map.insert("btn_select_file", "选择 APK 文件");
            map.insert("btn_install_apk", "安装 APK");
            map.insert("msg_latest_version", "最新版本：");
            map.insert("msg_current_version", "当前版本：");
            map.insert("error_title", "错误");
            map.insert("success_title", "成功");
        }
    }
    map
}
