mod config;
mod audio;
mod autostart;
mod hotkey;
mod tray;
mod gui;

use anyhow::Result;
use config::AppConfig;
use hotkey::HotkeyManager;
use std::sync::Arc;
use tokio::sync::Mutex;
use log::{info, error};

fn main() -> Result<()> {
    // 创建tokio运行时
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(async_main())
}

async fn async_main() -> Result<()> {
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
    let audio_config = config.clone();
    let _hotkey_handle = tokio::spawn(async move {
        while let Some((action, _state)) = hotkey_receiver.recv().await {
            match action.as_str() {
                "switch_audio_device" => {
                    info!("收到切换音频设备热键");
                    
                    let config_guard = audio_config.lock().await;
                    let headphone_id = config_guard.audio.headphone_device_id.clone();
                    let speaker_id = config_guard.audio.speaker_device_id.clone();
                    drop(config_guard);
                    
                    // 在新的作用域中创建音频管理器，避免Send问题
                    if let Ok(audio_manager) = audio::AudioManager::new() {
                        // 获取当前设备
                        if let Ok(current_device) = audio_manager.get_current_device() {
                            if let Some(current) = current_device {
                                // 切换到另一个设备
                                let target_device_id = if let Some(headphone_id) = headphone_id {
                                    if current.id == headphone_id {
                                        speaker_id.unwrap_or_default()
                                    } else {
                                        headphone_id
                                    }
                                } else {
                                    // 如果没有配置耳机设备，尝试获取第一个可用设备
                                    if let Ok(devices) = audio_manager.get_audio_devices() {
                                        if devices.len() > 1 {
                                            if current.id == devices[0].id {
                                                devices[1].id.clone()
                                            } else {
                                                devices[0].id.clone()
                                            }
                                        } else {
                                            continue;
                                        }
                                    } else {
                                        continue;
                                    }
                                };
                                
                                if !target_device_id.is_empty() {
                                    match audio_manager.set_default_device(&target_device_id) {
                                        Ok(_) => {
                                            info!("音频设备已切换到: {}", target_device_id);
                                            // 这里可以添加通知逻辑
                                        }
                                        Err(e) => {
                                            error!("切换音频设备失败: {}", e);
                                        }
                                    }
                                }
                            }
                        }
                    }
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
    let headphone_icon_path = config_guard.audio.headphone_icon_path.clone();
    let speaker_icon_path = config_guard.audio.speaker_icon_path.clone();
    let _switch_hotkey = config_guard.audio.switch_hotkey.clone();
    drop(config_guard);
    
    // 创建托盘
    let icon_path = tray_icon_path.unwrap_or_else(|| "icons/icon.ico".to_string());
    let mut tray_manager = tray::TrayManager::new(
        &tooltip,
        Some(&icon_path),
        move || {
            info!("托盘图标被点击");
            // 打开设置窗口
            std::process::Command::new(std::env::current_exe().unwrap())
                .arg("--settings")
                .spawn()
                .ok();
        },
    )?;
    
    // 启动音频设备监听和切换逻辑
    let config_clone = config.clone();
    let headphone_icon = headphone_icon_path.clone();
    let speaker_icon = speaker_icon_path.clone();
    
    tokio::spawn(async move {
        let mut audio_manager = match audio::AudioManager::new() {
            Ok(manager) => manager,
            Err(e) => {
                error!("创建音频管理器失败: {}", e);
                return;
            }
        };
        
        let mut current_device = match audio_manager.get_current_device() {
            Ok(device) => device,
            Err(e) => {
                error!("获取当前音频设备失败: {}", e);
                None
            }
        };
        
        // 定期检查音频设备状态
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(5));
        
        loop {
            interval.tick().await;
            
            if let Ok(new_device) = audio_manager.get_current_device() {
                if current_device.as_ref().map(|d| &d.id) != new_device.as_ref().map(|d| &d.id) {
                    current_device = new_device.clone();
                    
                    // 更新托盘图标
                    let config_guard = config_clone.lock().await;
                    let icon_path = if let Some(device) = &current_device {
                        // 根据设备名称判断是耳机还是扬声器
                        if device.name.to_lowercase().contains("headphone") ||
                           device.name.to_lowercase().contains("耳机") {
                            headphone_icon.clone().unwrap_or_else(|| "icons/tf1.ico".to_string())
                        } else {
                            speaker_icon.clone().unwrap_or_else(|| "icons/tf2.ico".to_string())
                        }
                    } else {
                        "icons/icon.ico".to_string()
                    };
                    drop(config_guard);
                    
                    if let Err(e) = tray_manager.update_icon(&icon_path) {
                        error!("更新托盘图标失败: {}", e);
                    }
                }
            }
        }
    });
    
    // 保持托盘运行
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
}
