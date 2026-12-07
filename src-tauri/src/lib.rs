use serde::{Deserialize, Serialize};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tauri::Manager;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

const DATA_FILE_NAME: &str = "anime_tracker_data.json";
const NETWORK_CFG_NAME: &str = "network_config.json";
const STORAGE_CFG_NAME: &str = "storage_dir.txt";
const PORTABLE_FOLDER_NAME: &str = "AnimeTrackerData";
#[allow(dead_code)]
const APP_IDENTIFIER: &str = "com.animetracker.pro";

fn contained_fullscreen_script(only_subframes: bool) -> String {
    let template = r#"
(function() {
  if (window.__atpContainedFsInstalled) return;
  window.__atpContainedFsInstalled = true;
  var ONLY_SUBFRAMES = __ONLY_SUBFRAMES__;
  if (ONLY_SUBFRAMES && window === window.top) return;

  var fsEl = null;

  function ensureStyle() {
    if (document.getElementById('__atp_vp_fs_style')) return;
    var st = document.createElement('style');
    st.id = '__atp_vp_fs_style';
    st.textContent =
      '[data-atp-vp-fs="1"]{position:fixed!important;inset:0!important;top:0!important;left:0!important;right:0!important;bottom:0!important;width:100vw!important;height:100vh!important;max-width:none!important;max-height:none!important;min-width:100vw!important;min-height:100vh!important;margin:0!important;transform:none!important;z-index:2147483647!important;background:#000!important;object-fit:contain!important;}' +
      '[data-atp-vp-fs-ancestor="1"]{transform:none!important;filter:none!important;perspective:none!important;clip-path:none!important;contain:none!important;overflow:visible!important;z-index:2147483646!important;}' +
      'html[data-atp-vp-fs-lock="1"],body[data-atp-vp-fs-lock="1"]{overflow:hidden!important;}';
    (document.head || document.documentElement).appendChild(st);
  }

  function clearAttrs() {
    var cur = document.querySelectorAll('[data-atp-vp-fs="1"]');
    for (var i = 0; i < cur.length; i++) cur[i].removeAttribute('data-atp-vp-fs');
    var anc = document.querySelectorAll('[data-atp-vp-fs-ancestor="1"]');
    for (var j = 0; j < anc.length; j++) anc[j].removeAttribute('data-atp-vp-fs-ancestor');
    if (document.documentElement) document.documentElement.removeAttribute('data-atp-vp-fs-lock');
    if (document.body) document.body.removeAttribute('data-atp-vp-fs-lock');
  }

  function emitFsChange(target) {
    try {
      var ev1 = new Event('fullscreenchange', { bubbles: true });
      var ev2 = new Event('webkitfullscreenchange', { bubbles: true });
      document.dispatchEvent(ev1);
      document.dispatchEvent(ev2);
      if (target && target !== document) {
        target.dispatchEvent(new Event('fullscreenchange', { bubbles: true }));
        target.dispatchEvent(new Event('webkitfullscreenchange', { bubbles: true }));
      }
    } catch (_) {}
  }

  function enterContained(el, fromChild) {
    if (!el || !(el instanceof Element)) el = document.documentElement;
    ensureStyle();
    clearAttrs();
    fsEl = el;
    el.setAttribute('data-atp-vp-fs', '1');
    var p = el.parentElement;
    while (p && p !== document.documentElement) {
      p.setAttribute('data-atp-vp-fs-ancestor', '1');
      p = p.parentElement;
    }
    if (document.documentElement) document.documentElement.setAttribute('data-atp-vp-fs-lock', '1');
    if (document.body) document.body.setAttribute('data-atp-vp-fs-lock', '1');

    if (!ONLY_SUBFRAMES && !fromChild && window !== window.top && window.parent) {
      try {
        window.parent.postMessage({ __atpVpFs: 'enter' }, '*');
      } catch (_) {}
    } else if (!ONLY_SUBFRAMES && window !== window.top && window.parent) {
      try {
        window.parent.postMessage({ __atpVpFs: 'enter' }, '*');
      } catch (_) {}
    }
    emitFsChange(el);
    return Promise.resolve();
  }

  function exitContained(fromChild) {
    var prev = fsEl;
    fsEl = null;
    clearAttrs();
    if (!ONLY_SUBFRAMES && window !== window.top && window.parent) {
      try {
        window.parent.postMessage({ __atpVpFs: 'exit' }, '*');
      } catch (_) {}
    }
    if (!fromChild && prev && prev.tagName === 'IFRAME' && prev.contentWindow) {
      try {
        prev.contentWindow.postMessage({ __atpVpFs: 'exitFromParent' }, '*');
      } catch (_) {}
    }
    emitFsChange(prev || document);
    return Promise.resolve();
  }

  function getActiveFs() {
    return fsEl && fsEl.isConnected ? fsEl : null;
  }

  try {
    ['requestFullscreen', 'webkitRequestFullscreen', 'webkitRequestFullScreen', 'mozRequestFullScreen', 'msRequestFullscreen'].forEach(function(fn) {
      Element.prototype[fn] = function() {
        return enterContained(this, false);
      };
    });
    if (typeof HTMLVideoElement !== 'undefined') {
      HTMLVideoElement.prototype.webkitEnterFullscreen = function() {
        return enterContained(this, false);
      };
      HTMLVideoElement.prototype.webkitExitFullscreen = function() {
        return exitContained(false);
      };
    }
    ['exitFullscreen', 'webkitExitFullscreen', 'webkitCancelFullScreen', 'mozCancelFullScreen', 'msExitFullscreen'].forEach(function(fn) {
      Document.prototype[fn] = function() {
        return exitContained(false);
      };
    });
    ['fullscreenElement', 'webkitFullscreenElement', 'mozFullScreenElement', 'msFullscreenElement'].forEach(function(prop) {
      Object.defineProperty(Document.prototype, prop, {
        configurable: true,
        get: function() { return getActiveFs(); }
      });
    });
    ['fullscreen', 'webkitIsFullScreen', 'mozFullScreen'].forEach(function(prop) {
      Object.defineProperty(Document.prototype, prop, {
        configurable: true,
        get: function() { return Boolean(getActiveFs()); }
      });
    });
    ['fullscreenEnabled', 'webkitFullscreenEnabled', 'mozFullScreenEnabled', 'msFullscreenEnabled'].forEach(function(prop) {
      Object.defineProperty(Document.prototype, prop, {
        configurable: true,
        get: function() { return true; }
      });
    });
  } catch (_) {}

  window.addEventListener('message', function(e) {
    if (!e || !e.data || !e.data.__atpVpFs) return;
    if (e.data.__atpVpFs === 'enter' && !ONLY_SUBFRAMES) {
      var frames = document.querySelectorAll('iframe');
      for (var i = 0; i < frames.length; i++) {
        if (frames[i].contentWindow === e.source) {
          enterContained(frames[i], true);
          break;
        }
      }
    } else if (e.data.__atpVpFs === 'exit' && !ONLY_SUBFRAMES) {
      if (getActiveFs() && getActiveFs().tagName === 'IFRAME') {
        exitContained(true);
      }
    } else if (e.data.__atpVpFs === 'exitFromParent') {
      if (getActiveFs()) exitContained(false);
    }
  });

  window.addEventListener('keydown', function(e) {
    if (e.key === 'Escape' && getActiveFs()) {
      e.preventDefault();
      e.stopPropagation();
      exitContained(false);
    }
  }, true);
})();
"#;
    template.replace("__ONLY_SUBFRAMES__", if only_subframes { "true" } else { "false" })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetworkConfig {
    pub proxy_server: String,
    pub disable_quic: bool,
    pub block_webrtc_leak: bool,
    pub prevent_dns_leak: bool,
    pub ignore_cert_errors: bool,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            proxy_server: String::new(),
            disable_quic: true,
            block_webrtc_leak: true,
            prevent_dns_leak: true,
            ignore_cert_errors: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedProxyPort {
    pub port: u16,
    pub label: String,
    pub suggested_url: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowsProxyDetection {
    pub system_proxy_enabled: bool,
    pub system_proxy_server: String,
    pub auto_config_url: String,
    pub detected_ports: Vec<DetectedProxyPort>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetectedBrowser {
    pub id: String,
    pub name: String,
    pub exe_path: String,
    pub supports_app_mode: bool,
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

fn extract_proxy_host(proxy: &str) -> String {
    let first_entry = proxy.trim().split(';').next().unwrap_or(proxy).trim();
    let without_eq = first_entry.split('=').last().unwrap_or(first_entry).trim();
    let without_scheme = without_eq
        .split("://")
        .last()
        .unwrap_or(without_eq)
        .split('@')
        .last()
        .unwrap_or(without_eq)
        .trim();
    let host = if without_scheme.starts_with('[') {
        without_scheme
            .split(']')
            .next()
            .unwrap_or("")
            .trim_start_matches('[')
            .trim()
    } else {
        without_scheme.split(':').next().unwrap_or("").trim()
    };
    if host.is_empty() {
        "127.0.0.1".to_string()
    } else {
        host.to_string()
    }
}

fn normalize_windows_proxy_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.contains("://") {
        return sanitize_proxy_arg(trimmed);
    }
    if trimmed.contains('=') {
        let mut chosen: Option<&str> = None;
        for part in trimmed.split(';') {
            let p = part.trim();
            let lower = p.to_ascii_lowercase();
            if lower.starts_with("https=") {
                chosen = p.split_once('=').map(|(_, v)| v.trim());
                break;
            }
            if chosen.is_none() && (lower.starts_with("http=") || lower.starts_with("socks=")) {
                chosen = p.split_once('=').map(|(_, v)| v.trim());
            }
        }
        let addr = chosen.unwrap_or("").trim();
        if addr.is_empty() {
            return None;
        }
        let candidate = if trimmed.to_ascii_lowercase().contains("socks=") && !trimmed.to_ascii_lowercase().contains("http=") {
            format!("socks5://{addr}")
        } else {
            format!("http://{addr}")
        };
        return sanitize_proxy_arg(&candidate);
    }
    sanitize_proxy_arg(&format!("http://{trimmed}"))
}

fn read_windows_registry_proxy() -> (bool, String, String) {
    #[cfg(target_os = "windows")]
    {
        let mut enabled = false;
        let mut server = String::new();
        let mut pac = String::new();
        if let Ok(out) = Command::new("reg")
            .args([
                "query",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    let key = parts[0];
                    let val = parts[2..].join(" ");
                    if key.eq_ignore_ascii_case("ProxyEnable") {
                        enabled = val == "0x1" || val == "1";
                    } else if key.eq_ignore_ascii_case("ProxyServer") {
                        server = val;
                    } else if key.eq_ignore_ascii_case("AutoConfigURL") {
                        pac = val;
                    }
                }
            }
        }
        return (enabled, server, pac);
    }
    #[cfg(not(target_os = "windows"))]
    {
        (false, String::new(), String::new())
    }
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
    if cfg.disable_quic {
        args.push("--disable-quic".to_string());
    }
    if cfg.block_webrtc_leak {
        args.push("--force-webrtc-ip-handling-policy=disable_non_proxied_udp".to_string());
    }
    if cfg.prevent_dns_leak {
        args.push("--disable-features=DnsOverHttps,UseDnsHttpsSvcb".to_string());
    }

    let effective_proxy = sanitize_proxy_arg(&cfg.proxy_server).or_else(|| {
        let (enabled, sys_server, _) = read_windows_registry_proxy();
        if enabled {
            normalize_windows_proxy_url(&sys_server)
        } else {
            None
        }
    });

    if let Some(proxy) = effective_proxy {
        args.push(format!("--proxy-server={proxy}"));
        if cfg.prevent_dns_leak {
            let host = extract_proxy_host(&proxy);
            let mut rules = String::from("MAP * ~NOTFOUND , EXCLUDE 127.0.0.1 , EXCLUDE localhost");
            if !host.eq_ignore_ascii_case("localhost") && host != "127.0.0.1" {
                rules.push_str(&format!(" , EXCLUDE {host}"));
            }
            args.push(format!("\"--host-resolver-rules={rules}\""));
        }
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
        block_webrtc_leak: config.block_webrtc_leak,
        prevent_dns_leak: config.prevent_dns_leak,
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
async fn cmd_detect_windows_proxy() -> Result<WindowsProxyDetection, String> {
    let (system_proxy_enabled, system_proxy_server, auto_config_url) =
        read_windows_registry_proxy();
    let mut result = WindowsProxyDetection {
        system_proxy_enabled,
        system_proxy_server,
        auto_config_url,
        detected_ports: Vec::new(),
    };

    let candidates: &[(u16, &str, &str)] = &[
        (7890, "Clash / Mihomo 混合端口", "http://127.0.0.1:7890"),
        (7897, "Clash Verge Rev 端口", "http://127.0.0.1:7897"),
        (10809, "v2rayN HTTP 端口", "http://127.0.0.1:10809"),
        (10808, "v2rayN SOCKS5 端口", "socks5://127.0.0.1:10808"),
        (2080, "NekoRay / Sing-box 端口", "http://127.0.0.1:2080"),
        (1080, "通用 SOCKS5 端口", "socks5://127.0.0.1:1080"),
        (7891, "Clash SOCKS5 端口", "socks5://127.0.0.1:7891"),
    ];

    for &(port, label, suggested) in candidates {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if TcpStream::connect_timeout(&addr, Duration::from_millis(65)).is_ok() {
            result.detected_ports.push(DetectedProxyPort {
                port,
                label: label.to_string(),
                suggested_url: suggested.to_string(),
            });
        }
    }

    Ok(result)
}

#[tauri::command]
fn cmd_restart_app(app: tauri::AppHandle) {
    app.restart();
}

#[tauri::command]
async fn cmd_is_fullscreen(window: tauri::WebviewWindow) -> Result<bool, String> {
    window
        .is_fullscreen()
        .map_err(|e| format!("获取全屏状态失败: {e}"))
}

#[tauri::command]
async fn cmd_toggle_fullscreen(window: tauri::WebviewWindow) -> Result<bool, String> {
    let cur = window
        .is_fullscreen()
        .map_err(|e| format!("读取全屏状态失败: {e}"))?;
    let next = !cur;
    window
        .set_fullscreen(next)
        .map_err(|e| format!("切换全屏失败: {e}"))?;
    Ok(next)
}

#[tauri::command]
async fn cmd_open_player_window(
    app: tauri::AppHandle,
    url: String,
    title: String,
    incognito: Option<bool>,
) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err("仅支持播放 http/https 网页或视频地址".to_string());
    }
    let parsed_url: tauri::Url = trimmed
        .parse()
        .map_err(|e| format!("播放地址解析失败: {e}"))?;

    let use_incognito = incognito.unwrap_or(false);
    let win_title = if title.trim().is_empty() {
        if use_incognito {
            "追番养肥看板 · 无痕播放窗".to_string()
        } else {
            "追番养肥看板 · 内置播放窗".to_string()
        }
    } else if use_incognito {
        format!("正在播放(无痕防缓存) · {}", title.trim())
    } else {
        format!("正在播放 · {}", title.trim())
    };

    if use_incognito {
        if let Some(existing) = app.get_webview_window("inapp-player") {
            let _ = existing.close();
        }
    } else if let Some(existing) = app.get_webview_window("inapp-player") {
        existing
            .navigate(parsed_url)
            .map_err(|e| format!("跳转播放地址失败: {e}"))?;
        let _ = existing.set_title(&win_title);
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    let label = if use_incognito {
        "inapp-player-incognito"
    } else {
        "inapp-player"
    };

    if use_incognito {
        if let Some(existing_inc) = app.get_webview_window(label) {
            existing_inc
                .navigate(parsed_url)
                .map_err(|e| format!("跳转播放地址失败: {e}"))?;
            let _ = existing_inc.set_title(&win_title);
            let _ = existing_inc.unminimize();
            let _ = existing_inc.show();
            let _ = existing_inc.set_focus();
            return Ok(());
        }
    }

    let player_fs_script = contained_fullscreen_script(false);

    tauri::WebviewWindowBuilder::new(
        &app,
        label,
        tauri::WebviewUrl::External(parsed_url),
    )
    .title(&win_title)
    .inner_size(1200.0, 740.0)
    .min_inner_size(640.0, 420.0)
    .center()
    .incognito(use_incognito)
    .initialization_script(&player_fs_script)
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

#[cfg(target_os = "windows")]
fn find_exe_via_reg_app_paths(exe_name: &str) -> Option<String> {
    let subkeys = [
        format!(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe_name}"),
        format!(r"HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{exe_name}"),
    ];
    for key in subkeys {
        if let Ok(out) = Command::new("reg")
            .args(["query", &key, "/ve"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if let Some(idx) = line.find("REG_SZ") {
                    let raw = line[idx + 6..].trim().trim_matches('"');
                    if !raw.is_empty() && Path::new(raw).exists() {
                        return Some(raw.to_string());
                    }
                }
            }
        }
    }
    None
}

#[cfg(target_os = "windows")]
fn find_windows_browser_exe(exe_name: &str, rel_paths: &[&str]) -> Option<String> {
    let roots = ["PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA"];
    for env_key in roots {
        if let Ok(root) = std::env::var(env_key) {
            for rel in rel_paths {
                let candidate = PathBuf::from(&root).join(rel);
                if candidate.exists() {
                    return Some(candidate.to_string_lossy().to_string());
                }
            }
        }
    }
    find_exe_via_reg_app_paths(exe_name)
}

#[tauri::command]
async fn cmd_detect_browsers() -> Result<Vec<DetectedBrowser>, String> {
    let mut list = Vec::new();

    #[cfg(target_os = "windows")]
    {
        let specs: &[(&str, &str, &str, &[&str], bool)] = &[
            (
                "brave",
                "Brave 浏览器",
                "brave.exe",
                &[r"BraveSoftware\Brave-Browser\Application\brave.exe"],
                true,
            ),
            (
                "edge",
                "Microsoft Edge",
                "msedge.exe",
                &[r"Microsoft\Edge\Application\msedge.exe"],
                true,
            ),
            (
                "firefox",
                "Mozilla Firefox",
                "firefox.exe",
                &[r"Mozilla Firefox\firefox.exe"],
                false,
            ),
            (
                "chrome",
                "Google Chrome",
                "chrome.exe",
                &[r"Google\Chrome\Application\chrome.exe"],
                true,
            ),
        ];

        for &(id, name, exe_name, rels, supports_app) in specs {
            if let Some(path) = find_windows_browser_exe(exe_name, rels) {
                list.push(DetectedBrowser {
                    id: id.to_string(),
                    name: name.to_string(),
                    exe_path: path,
                    supports_app_mode: supports_app,
                });
            }
        }
    }

    Ok(list)
}

#[cfg(target_os = "windows")]
mod win32_topmost {
    use std::collections::HashSet;
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use std::path::Path;
    use std::time::{Duration, Instant};

    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const GW_OWNER: u32 = 4;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOPMOST: i32 = 0x0000_0008;
    const HWND_TOPMOST: isize = -1;
    const HWND_NOTOPMOST: isize = -2;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(
            lp_enum_func: unsafe extern "system" fn(isize, isize) -> i32,
            l_param: isize,
        ) -> i32;
        fn IsWindow(h_wnd: isize) -> i32;
        fn IsWindowVisible(h_wnd: isize) -> i32;
        fn IsIconic(h_wnd: isize) -> i32;
        fn GetForegroundWindow() -> isize;
        fn GetWindowThreadProcessId(h_wnd: isize, lpdw_process_id: *mut u32) -> u32;
        fn GetWindow(h_wnd: isize, u_cmd: u32) -> isize;
        fn GetWindowTextLengthW(h_wnd: isize) -> i32;
        fn GetWindowLongW(h_wnd: isize, n_index: i32) -> i32;
        fn SetWindowPos(
            h_wnd: isize,
            h_wnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            u_flags: u32,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
        fn OpenProcess(
            dw_desired_access: u32,
            b_inherit_handle: i32,
            dw_process_id: u32,
        ) -> isize;
        fn QueryFullProcessImageNameW(
            h_process: isize,
            dw_flags: u32,
            lp_exe_name: *mut u16,
            lpdw_size: *mut u32,
        ) -> i32;
        fn CloseHandle(h_object: isize) -> i32;
    }

    struct EnumState {
        target_exe_name: String,
        self_pid: u32,
        matched: Vec<isize>,
    }

    fn process_exe_filename(pid: u32) -> Option<String> {
        unsafe {
            let hproc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if hproc == 0 {
                return None;
            }
            let mut buf = [0u16; 1024];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(hproc, 0, buf.as_mut_ptr(), &mut size);
            CloseHandle(hproc);
            if ok == 0 || size == 0 {
                return None;
            }
            let path_os = OsString::from_wide(&buf[..size as usize]);
            let path = Path::new(&path_os);
            path.file_name()
                .map(|s| s.to_string_lossy().to_ascii_lowercase())
        }
    }

    unsafe extern "system" fn enum_proc(hwnd: isize, l_param: isize) -> i32 {
        if l_param == 0 {
            return 0;
        }
        let state = &mut *(l_param as *mut EnumState);

        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        if GetWindow(hwnd, GW_OWNER) != 0 {
            return 1;
        }
        if GetWindowTextLengthW(hwnd) <= 0 {
            return 1;
        }

        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == state.self_pid {
            return 1;
        }

        if let Some(exe_name) = process_exe_filename(pid) {
            if exe_name == state.target_exe_name {
                state.matched.push(hwnd);
            }
        }
        1
    }

    pub fn snapshot_browser_hwnds(target_exe_name: &str) -> HashSet<isize> {
        let self_pid = unsafe { GetCurrentProcessId() };
        let mut state = EnumState {
            target_exe_name: target_exe_name.to_ascii_lowercase(),
            self_pid,
            matched: Vec::new(),
        };
        unsafe {
            EnumWindows(enum_proc, &mut state as *mut EnumState as isize);
        }
        state.matched.into_iter().collect()
    }

    fn set_topmost_state(hwnd: isize, enable: bool) {
        unsafe {
            let insert_after = if enable { HWND_TOPMOST } else { HWND_NOTOPMOST };
            SetWindowPos(
                hwnd,
                insert_after,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn spawn_keep_above_board_watcher(
        target_exe_name: String,
        before_hwnds: HashSet<isize>,
        board_hwnd: isize,
    ) {
        std::thread::spawn(move || {
            let self_pid = unsafe { GetCurrentProcessId() };
            let discovery_deadline = Instant::now() + Duration::from_secs(10);
            let mut target_hwnd: isize = 0;

            while Instant::now() < discovery_deadline {
                std::thread::sleep(Duration::from_millis(120));
                if board_hwnd != 0 && unsafe { IsWindow(board_hwnd) } == 0 {
                    return;
                }
                let current = snapshot_browser_hwnds(&target_exe_name);
                let mut candidates: Vec<isize> = current
                    .into_iter()
                    .filter(|h| !before_hwnds.contains(h))
                    .collect();

                if !candidates.is_empty() {
                    let fg = unsafe { GetForegroundWindow() };
                    target_hwnd = if candidates.contains(&fg) {
                        fg
                    } else {
                        candidates.pop().unwrap_or(0)
                    };
                    if target_hwnd != 0 {
                        break;
                    }
                }
            }

            if target_hwnd == 0 {
                return;
            }

            loop {
                let target_alive = unsafe { IsWindow(target_hwnd) } != 0;
                let board_alive = board_hwnd == 0 || unsafe { IsWindow(board_hwnd) } != 0;
                if !target_alive || !board_alive {
                    if target_alive {
                        let has_topmost = unsafe {
                            (GetWindowLongW(target_hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0
                        };
                        if has_topmost {
                            set_topmost_state(target_hwnd, false);
                        }
                    }
                    break;
                }

                let (visible, minimized, fg, has_topmost) = unsafe {
                    (
                        IsWindowVisible(target_hwnd) != 0,
                        IsIconic(target_hwnd) != 0,
                        GetForegroundWindow(),
                        (GetWindowLongW(target_hwnd, GWL_EXSTYLE) & WS_EX_TOPMOST) != 0,
                    )
                };

                let mut fg_pid: u32 = 0;
                if fg != 0 {
                    unsafe {
                        GetWindowThreadProcessId(fg, &mut fg_pid);
                    }
                }

                let is_board_active = fg != 0 && (fg == board_hwnd || fg_pid == self_pid);
                let is_target_active = fg == target_hwnd;
                let should_be_topmost =
                    visible && !minimized && (is_board_active || is_target_active);

                if should_be_topmost && !has_topmost {
                    set_topmost_state(target_hwnd, true);
                } else if !should_be_topmost && has_topmost {
                    set_topmost_state(target_hwnd, false);
                }

                std::thread::sleep(Duration::from_millis(120));
            }
        });
    }
}

#[tauri::command]
async fn cmd_open_in_browser(
    app: tauri::AppHandle,
    url: String,
    browser_exe: String,
    app_mode: Option<bool>,
) -> Result<(), String> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return Err("仅支持打开 http/https 网页地址".to_string());
    }

    let exe_trimmed = browser_exe.trim();
    if exe_trimmed.is_empty() {
        return cmd_open_external_url(trimmed.to_string()).await;
    }

    let exe_lower = exe_trimmed.to_ascii_lowercase();
    let use_app = app_mode.unwrap_or(true);
    let is_firefox = exe_lower.contains("firefox");

    if (exe_trimmed.contains('\\') || exe_trimmed.contains('/')) && !Path::new(exe_trimmed).exists() {
        return Err(format!("找不到指定的浏览器程序: {exe_trimmed}"));
    }

    #[cfg(target_os = "windows")]
    let (target_exe_name, before_hwnds, board_hwnd) = if use_app {
        let exe_name = Path::new(exe_trimmed)
            .file_name()
            .map(|s| s.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let before = if !exe_name.is_empty() {
            win32_topmost::snapshot_browser_hwnds(&exe_name)
        } else {
            std::collections::HashSet::new()
        };
        let board = app
            .get_webview_window("main")
            .or_else(|| app.webview_windows().into_values().next())
            .and_then(|w| w.hwnd().ok())
            .map(|h| h.0 as isize)
            .unwrap_or(0);
        (exe_name, before, board)
    } else {
        (String::new(), std::collections::HashSet::new(), 0)
    };

    #[cfg(not(target_os = "windows"))]
    let _ = &app;

    let mut cmd = Command::new(exe_trimmed);
    if is_firefox {
        if use_app {
            cmd.arg("-new-window").arg(trimmed);
        } else {
            cmd.arg(trimmed);
        }
    } else if use_app {
        cmd.arg(format!("--app={trimmed}"));
    } else {
        cmd.arg(trimmed);
    }

    cmd.spawn()
        .map_err(|e| format!("启动指定浏览器失败: {e}"))?;

    #[cfg(target_os = "windows")]
    if use_app && !target_exe_name.is_empty() {
        win32_topmost::spawn_keep_above_board_watcher(target_exe_name, before_hwnds, board_hwnd);
    }

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    apply_startup_network_args();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Some(win_cfg) = app.config().app.windows.first() {
                let subframe_script = contained_fullscreen_script(true);
                tauri::WebviewWindowBuilder::from_config(app.handle(), win_cfg)?
                    .initialization_script(&subframe_script)
                    .build()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            cmd_load_data,
            cmd_save_data,
            cmd_wipe_all_disk_data,
            cmd_get_storage_dir,
            cmd_open_storage_dir,
            cmd_change_storage_dir,
            cmd_get_network_config,
            cmd_save_network_config,
            cmd_detect_windows_proxy,
            cmd_detect_browsers,
            cmd_restart_app,
            cmd_is_fullscreen,
            cmd_toggle_fullscreen,
            cmd_open_player_window,
            cmd_open_in_browser,
            cmd_open_local_target,
            cmd_open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
