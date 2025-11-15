use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub key_combination: String, // 例如: "Ctrl+Shift+A"
    pub action: String,          // 例如: "switch_audio_device"
    pub parameters: serde_json::Value,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceConfig {
    pub headphone_device_id: Option<String>,
    pub speaker_device_id: Option<String>,
    pub switch_hotkey: String, // 默认: "Ctrl+Shift+A"
    pub headphone_icon_path: Option<String>,
    pub speaker_icon_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub start_with_windows: bool,
    pub show_gui_on_startup: bool,
    pub minimize_to_tray_on_close: bool,
    pub tray_icon_path: Option<String>,
    pub tray_tooltip: String,
    pub audio: AudioDeviceConfig,
    pub hotkeys: Vec<HotkeyConfig>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            show_gui_on_startup: true,
            minimize_to_tray_on_close: true,
            tray_icon_path: Some("icons/icon.ico".to_string()),
            tray_tooltip: "GarnetsTool - 系统快捷键工具".to_string(),
            audio: AudioDeviceConfig {
                headphone_device_id: None,
                speaker_device_id: None,
                switch_hotkey: "Ctrl+Shift+A".to_string(),
                headphone_icon_path: Some("icons/tf1.ico".to_string()),
                speaker_icon_path: Some("icons/tf2.ico".to_string()),
            },
            hotkeys: vec![],
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path()?;
        
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: AppConfig = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            let config = AppConfig::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;
        
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        
        let content = serde_json::to_string_pretty(self)?;
        fs::write(&config_path, content)?;
        
        Ok(())
    }

    fn get_config_path() -> Result<PathBuf> {
        let mut path = dirs::config_dir()
            .ok_or_else(|| anyhow::anyhow!("无法获取配置目录"))?;
        
        path.push("garnetstool");
        path.push("config.json");
        
        Ok(path)
    }
}