use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::Manager;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const DATA_FILE_NAME: &str = "anime_tracker_data.json";
const NETWORK_CFG_NAME: &str = "network_config.json";
const STORAGE_CFG_NAME: &str = "storage_dir.txt";
const PORTABLE_FOLDER_NAME: &str = "AnimeTrackerData";
const APP_IDENTIFIER: &str = "com.animetracker.pro";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetworkConfig {
    pub proxy_server: String,
    pub disable_quic: bool,
    pub ignore_cert_errors: bool,
}

fn sanitize_proxy_arg(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.contains(char::is_whitespace) || trimmed.contains('"') || trimmed.contains('\'') {
        return None;
    }
    Some(trimmed.to_string())
}

fn read_network_config_from_path(path: &Path) -> Option<NetworkConfig> {
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<NetworkConfig>(&raw).ok()
}

fn find_startup_network_config() -> NetworkConfig {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let portable_cfg = exe_dir.join(PORTABLE_FOLDER_NAME).join(NETWORK_CFG_NAME);
            if let Some(cfg) = read_network_config_from_path(&portable_cfg) {
                return cfg;
            }
        }
    }

    #[cfg(target_os = "windows")]
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(local_app_data).join(APP_IDENTIFIER);
        if let Ok(custom_dir) = fs::read_to_string(base.join(STORAGE_CFG_NAME)) {
            let custom = custom_dir.trim();
            if !custom.is_empty() {
                if let Some(cfg) =
                    read_network_config_from_path(&PathBuf::from(custom).join(NETWORK_CFG_NAME))
                {
                    return cfg;
                }
            }
        }
        if let Some(cfg) = read_network_config_from_path(&base.join(NETWORK_CFG_NAME)) {
            return cfg;
        }
    }

    NetworkConfig::default()
}

fn apply_startup_network_args() {
    let cfg = find_startup_network_config();
    let mut args: Vec<String> = Vec::new();
    if let Ok(existing) = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS") {
        let t = existing.trim();
        if !t.is_empty() {
            args.push(t.to_string());
        }
    }

    args.push("--autoplay-policy=no-user-gesture-required".to_string());
    if let Some(proxy) = sanitize_proxy_arg(&cfg.proxy_server) {
        args.push(format!("--proxy-server={proxy}"));
    }
    if cfg.disable_quic {
        args.push("--disable-quic".to_string());
    }
    if cfg.ignore_cert_errors {
        args.push("--ignore-certificate-errors".to_string());
    }

    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", args.join(" "));
}

fn is_dir_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write_probe.tmp");
    if fs::write(&probe, b"ok").is_ok() {
        let _ = fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn storage_cfg_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("无法获取应用数据目录: {e}"))?;
    fs::create_dir_all(&base).map_err(|e| format!("无法创建配置目录: {e}"))?;
    Ok(base.join(STORAGE_CFG_NAME))
}

fn resolve_storage_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    if let Ok(cfg_path) = storage_cfg_path(app) {
        if let Ok(raw) = fs::read_to_string(&cfg_path) {
            let custom = raw.trim();
            if !custom.is_empty() {
                let p = PathBuf::from(custom);
                fs::create_dir_all(&p).map_err(|e| format!("无法创建自定义存储目录: {e}"))?;
                return Ok(p);
            }
        }
    }

    // Portable mode: prefer a folder beside the standalone .exe when writable
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let portable_dir = exe_dir.join(PORTABLE_FOLDER_NAME);
            if is_dir_writable(&portable_dir) {
                return Ok(portable_dir);
            }
        }
    }

    let fallback = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("无法定位数据目录: {e}"))?
        .join("data");
    fs::create_dir_all(&fallback).map_err(|e| format!("无法创建数据目录: {e}"))?;
    Ok(fallback)
}

#[tauri::command]
async fn cmd_load_data(app: tauri::AppHandle) -> Result<Option<String>, String> {
    let dir = resolve_storage_dir(&app)?;
    let data_file = dir.join(DATA_FILE_NAME);
    if !data_file.exists() {
        return Ok(None);
    }
    let content = fs::read_to_string(&data_file).map_err(|e| format!("读取本地数据失败: {e}"))?;
    Ok(Some(content))
}

#[tauri::command]
async fn cmd_save_data(app: tauri::AppHandle, json: String) -> Result<(), String> {
    let dir = resolve_storage_dir(&app)?;
    fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    let data_file = dir.join(DATA_FILE_NAME);
    let tmp_file = dir.join("anime_tracker_data.json.tmp");
    fs::write(&tmp_file, json.as_bytes()).map_err(|e| format!("写入临时文件失败: {e}"))?;
    if data_file.exists() {
        let _ = fs::remove_file(&data_file);
    }
    fs::rename(&tmp_file, &data_file).map_err(|e| format!("保存本地数据失败: {e}"))?;
    Ok(())
}

#[tauri::command]
async fn cmd_wipe_all_disk_data(app: tauri::AppHandle) -> Result<(), String> {
    let dir = resolve_storage_dir(&app)?;
    let data_file = dir.join(DATA_FILE_NAME);
    if data_file.exists() {
        fs::remove_file(&data_file).map_err(|e| format!("删除本地数据文件失败: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
async fn cmd_get_storage_dir(app: tauri::AppHandle) -> Result<String, String> {
    let dir = resolve_storage_dir(&app)?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn cmd_open_storage_dir(app: tauri::AppHandle) -> Result<(), String> {
    let dir = resolve_storage_dir(&app)?;
    fs::create_dir_all(&dir).map_err(|e| format!("无法创建存储目录: {e}"))?;
    open_path_with_os(&dir)
}

#[tauri::command]
async fn cmd_change_storage_dir(app: tauri::AppHandle, new_dir: String) -> Result<String, String> {
    let trimmed = new_dir.trim();
    if trimmed.is_empty() {
        return Err("目录路径不能为空".to_string());
    }
    let target_dir = PathBuf::from(trimmed);
    fs::create_dir_all(&target_dir).map_err(|e| format!("无法创建目标目录: {e}"))?;

    if let Ok(old_dir) = resolve_storage_dir(&app) {
        let old_file = old_dir.join(DATA_FILE_NAME);
        let new_file = target_dir.join(DATA_FILE_NAME);
        if old_dir != target_dir && old_file.exists() && !new_file.exists() {
            fs::copy(&old_file, &new_file).map_err(|e| format!("迁移现有数据失败: {e}"))?;
        }
    }

    let cfg_path = storage_cfg_path(&app)?;
    fs::write(&cfg_path, trimmed.as_bytes()).map_err(|e| format!("保存存储路径配置失败: {e}"))?;
    Ok(target_dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn cmd_get_network_config(app: tauri::AppHandle) -> Result<NetworkConfig, String> {
    let dir = resolve_storage_dir(&app)?;
    let cfg_path = dir.join(NETWORK_CFG_NAME);
    if let Some(cfg) = read_network_config_from_path(&cfg_path) {
        return Ok(cfg);
    }
    Ok(find_startup_network_config())
}

#[tauri::command]
async fn cmd_save_network_config(app: tauri::AppHandle, config: NetworkConfig) -> Result<(), String> {
    let sanitized = NetworkConfig {
        proxy_server: config.proxy_server.trim().to_string(),
        disable_quic: config.disable_quic,
        ignore_cert_errors: config.ignore_cert_errors,
    };
    if !sanitized.proxy_server.is_empty() && sanitize_proxy_arg(&sanitized.proxy_server).is_none() {
        return Err("代理地址格式无效，请勿包含空格或引号，例如 http://127.0.0.1:7890".to_string());
    }

    let json = serde_json::to_string_pretty(&sanitized)
        .map_err(|e| format!("序列化网络配置失败: {e}"))?;

    let dir = resolve_storage_dir(&app)?;
    fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
    fs::write(dir.join(NETWORK_CFG_NAME), json.as_bytes())
        .map_err(|e| format!("保存网络配置失败: {e}"))?;

    if let Ok(local_base) = app.path().app_local_data_dir() {
        let _ = fs::create_dir_all(&local_base);
        let _ = fs::write(local_base.join(NETWORK_CFG_NAME), json.as_bytes());
    }
    Ok(())
}

#[tauri::command]
fn cmd_restart_app(app: tauri::AppHandle) {
    app.restart();
}

#[tauri::command]
async fn cmd_open_player_window(
    app: tauri::AppHandle,
    url: String,
    title: String,
) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err("仅支持播放 http/https 网页或视频地址".to_string());
    }
    let parsed_url: tauri::Url = trimmed
        .parse()
        .map_err(|e| format!("播放地址解析失败: {e}"))?;

    let win_title = if title.trim().is_empty() {
        "追番养肥看板 · 内置播放窗".to_string()
    } else {
        format!("正在播放 · {}", title.trim())
    };

    if let Some(existing) = app.get_webview_window("inapp-player") {
        existing
            .navigate(parsed_url)
            .map_err(|e| format!("跳转播放地址失败: {e}"))?;
        let _ = existing.set_title(&win_title);
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    tauri::WebviewWindowBuilder::new(
        &app,
        "inapp-player",
        tauri::WebviewUrl::External(parsed_url),
    )
    .title(&win_title)
    .inner_size(1200.0, 740.0)
    .min_inner_size(640.0, 420.0)
    .center()
    .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0")
    .build()
    .map_err(|e| format!("创建内置播放窗口失败: {e}"))?;

    Ok(())
}

fn open_path_with_os(path: &Path) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer.exe")
            .arg(path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("无法打开目录: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("无法打开目录: {e}"))?;
        return Ok(());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| format!("无法打开目录: {e}"))?;
        return Ok(());
    }
}

#[tauri::command]
async fn cmd_open_local_target(path: String, action: String, exe: String) -> Result<(), String> {
    let trimmed_path = path.trim();
    if trimmed_path.is_empty() {
        return Err("路径不能为空".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        match action.as_str() {
            "reveal" => {
                Command::new("explorer.exe")
                    .arg(format!("/select,{}", trimmed_path))
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| format!("打开资源管理器失败: {e}"))?;
            }
            "openas" => {
                Command::new("rundll32.exe")
                    .args(["shell32.dll,OpenAs_RunDLL", trimmed_path])
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| format!("弹出打开方式失败: {e}"))?;
            }
            "with" => {
                let exe_trimmed = exe.trim();
                if exe_trimmed.is_empty() {
                    return Err("未指定打开程序路径".to_string());
                }
                Command::new(exe_trimmed)
                    .arg(trimmed_path)
                    .spawn()
                    .map_err(|e| format!("调用指定程序失败: {e}"))?;
            }
            _ => {
                Command::new("explorer.exe")
                    .arg(trimmed_path)
                    .creation_flags(CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| format!("打开本地目标失败: {e}"))?;
            }
        }
        return Ok(());
    }

    #[cfg(target_os = "macos")]
    {
        let _ = exe;
        match action.as_str() {
            "reveal" => {
                Command::new("open")
                    .args(["-R", trimmed_path])
                    .spawn()
                    .map_err(|e| format!("显示文件失败: {e}"))?;
            }
            _ => {
                Command::new("open")
                    .arg(trimmed_path)
                    .spawn()
                    .map_err(|e| format!("打开文件失败: {e}"))?;
            }
        }
        return Ok(());
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = (action, exe);
        Command::new("xdg-open")
            .arg(trimmed_path)
            .spawn()
            .map_err(|e| format!("打开文件失败: {e}"))?;
        return Ok(());
    }
}

#[tauri::command]
async fn cmd_open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err("仅支持打开 http/https 网页地址".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", trimmed])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("无法打开外部浏览器: {e}"))?;
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("无法打开外部浏览器: {e}"))?;
        return Ok(());
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        Command::new("xdg-open")
            .arg(trimmed)
            .spawn()
            .map_err(|e| format!("无法打开外部浏览器: {e}"))?;
        return Ok(());
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    apply_startup_network_args();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            cmd_load_data,
            cmd_save_data,
            cmd_wipe_all_disk_data,
            cmd_get_storage_dir,
            cmd_open_storage_dir,
            cmd_change_storage_dir,
            cmd_get_network_config,
            cmd_save_network_config,
            cmd_restart_app,
            cmd_open_player_window,
            cmd_open_local_target,
            cmd_open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
