use tauri_plugin_updater::UpdaterExt;
use serde::{Serialize, Deserialize};
use tauri::Manager;
use tauri::WebviewUrl;
use dirs;

#[derive(Serialize, Deserialize)]
pub struct UpdateInfo {
    pub available: bool,
    pub version: Option<String>,
    pub body: Option<String>,
}

#[tauri::command]
async fn check_for_update(app: tauri::AppHandle) -> Result<UpdateInfo, String> {
    #[cfg(desktop)]
    {
        let updater = app.updater_builder().build().map_err(|e| e.to_string())?;
        
        match updater.check().await {
            Ok(Some(update)) => {
                Ok(UpdateInfo {
                    available: true,
                    version: Some(update.version),
                    body: update.body,
                })
            }
            Ok(None) => {
                Ok(UpdateInfo { available: false, version: None, body: None })
            }
            Err(e) => Err(e.to_string())
        }
    }
    
    #[cfg(not(desktop))]
    {
        Ok(UpdateInfo { available: false, version: None, body: None })
    }
}

#[tauri::command]
async fn download_and_install_update(app: tauri::AppHandle) -> Result<(), String> {
    let updater = app.updater_builder().build().map_err(|e| e.to_string())?;
    
    match updater.check().await {
        Ok(Some(update)) => {
            let desktop_path = dirs::desktop_dir().ok_or("无法获取桌面路径")?;
            let file_name = format!("七次特会_{}_x64-setup.exe", update.version);
            let dest_path = desktop_path.join(&file_name);
            
            let response = reqwest::blocking::get(update.download_url.as_str())
                .map_err(|e| e.to_string())?;
            let body = response.bytes().map_err(|e| e.to_string())?;
            
            std::fs::write(&dest_path, body).map_err(|e| e.to_string())?;
            
            let main_window = app.get_webview_window("main").ok_or("窗口不存在")?;
            let _ = main_window.eval(&format!(r#"if (confirm('✅ 已保存安装包到桌面:\n{}\n\n是否立即安装？')) {{ window.__TAURI__.core.invoke('do_install_update').then(() => alert('开始安装...')).catch(e => alert('安装失败: ' + e)); }}"#, file_name));
            Ok(())
        }
        Ok(None) => Err("没有可用更新".to_string()),
        Err(e) => Err(e.to_string())
    }
}

#[tauri::command]
async fn do_install_update(app: tauri::AppHandle) -> Result<(), String> {
    let updater = app.updater_builder().build().map_err(|e| e.to_string())?;
    
    match updater.check().await {
        Ok(Some(update)) => {
            update.download_and_install(
                |_chunk, _total| {},
                || {}
            ).await.map_err(|e| e.to_string())?;
            Ok(())
        }
        Ok(None) => Err("没有可用更新".to_string()),
        Err(e) => Err(e.to_string())
    }
}

#[tauri::command]
async fn open_url(app: tauri::AppHandle, url: String) -> Result<(), String> {
    tauri::WebviewWindowBuilder::new(
        &app,
        "external",
        WebviewUrl::External(url.parse::<reqwest::Url>().map_err(|e| e.to_string())?)
    ).build().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![check_for_update, download_and_install_update, do_install_update, open_url])
        .setup(|app| {
            let handle = app.handle().clone();
            let main_window = app.get_webview_window("main").unwrap();
            
            let _ = main_window.eval(r#"
                document.addEventListener('click', function(e) {
                    var link = e.target.closest('a[target=_blank]');
                    if (link) {
                        e.preventDefault();
                        link.removeAttribute('target');
                        link.click();
                    }
                });
            "#);
            
            tauri::async_runtime::spawn(async move {
                eprintln!("[Updater] Checking for updates...");
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                
                let builder = handle.updater_builder();
                match builder.build() {
                    Ok(updater) => {
                        match updater.check().await {
                            Ok(Some(update)) => {
                                eprintln!("[Updater] New version found: {}", update.version);
                                let body = update.body.unwrap_or_else(|| "暂无更新说明".to_string());
                                let version = update.version.clone();
                                
                                let code = format!(
                                    "if (confirm('New version: {} \\n\\n{}')) {{ window.__TAURI__.core.invoke('download_and_install_update').then(() => alert('Update complete, app will restart')).catch(e => alert('Download failed: ' + e)); }}",
                                    version, body
                                );
                                let _ = main_window.eval(&code);
                            }
                            Ok(None) => {
                                eprintln!("[Updater] No updates available");
                            }
                            Err(e) => {
                                eprintln!("[Updater] Check failed: {}", e);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("[Updater] Builder failed: {}", e);
                    }
                }
            });
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}