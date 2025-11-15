mod config;
mod hotkey;
mod tray;
mod gui;

use anyhow::Result;
use config::AppConfig;
use hotkey::HotkeyManager;
use std::sync::Arc;
use tokio::sync::Mutex;
use log::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志
    env_logger::init();
    
    info!("GarnetsTool 启动中...");
    
    // 加载配置
    let config = Arc::new(Mutex::new(AppConfig::load()?));
    let config_guard = config.lock().await;
    
    // 检查是否显示GUI（GUI必须在主线程运行）
    let show_gui = std::env::args().any(|arg| arg == "--settings");
    
    // 初始化热键管理器
    let (mut hotkey_manager, mut hotkey_receiver) = HotkeyManager::new()?;
    
    // 注册音频切换热键
    if !config_guard.audio.switch_hotkey.is_empty() {
        hotkey_manager.register_hotkey(
            1,
            &config_guard.audio.switch_hotkey,
            "switch_audio_device".to_string(),
        )?;
    }
    
    // 启动热键事件监听器
    hotkey_manager.start_event_listener()?;
    
    drop(config_guard);
    
    // 处理热键事件
    let _hotkey_handle = tokio::spawn(async move {
        while let Some((action, _state)) = hotkey_receiver.recv().await {
            match action.as_str() {
                "switch_audio_device" => {
                    info!("收到切换音频设备热键");
                    // 这里可以添加音频切换逻辑
                }
                _ => {
                    info!("未知操作: {}", action);
                }
            }
        }
    });
    
    // 显示设置窗口（在主线程运行）
    if show_gui {
        info!("显示设置窗口");
        let gui_config = config.clone();
        
        // GUI必须在主线程运行，所以这里直接调用
        std::thread::spawn(move || {
            if let Err(e) = gui::run_settings_gui(gui_config) {
                error!("GUI运行失败: {}", e);
            }
        });
        
        // GUI关闭后退出程序
        return Ok(());
    }
    
    // 否则在后台运行托盘
    info!("在后台运行托盘");
    let tray_config = config.clone();
    
    // 托盘可以在主线程运行
    init_tray(tray_config).await?;
    
    Ok(())
}

async fn init_tray(config: Arc<Mutex<AppConfig>>) -> Result<()> {
    let config_guard = config.lock().await;
    let tooltip = config_guard.tray_tooltip.clone();
    let tray_icon_path = config_guard.tray_icon_path.clone();
    let _headphone_icon_path = config_guard.audio.headphone_icon_path.clone();
    let _speaker_icon_path = config_guard.audio.speaker_icon_path.clone();
    drop(config_guard);
    
    // 创建托盘
    let icon_path = tray_icon_path.unwrap_or_else(|| "icons/icon.ico".to_string());
    let _tray = tray::TrayManager::new(
        &tooltip,
        Some(&icon_path),
        move || {
            info!("托盘图标被点击");
            // 这里可以添加点击托盘图标时的逻辑
        },
    )?;
    
    // 保持托盘运行
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}
