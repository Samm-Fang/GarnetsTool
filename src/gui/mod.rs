use crate::audio::AudioManager;
use crate::config::AppConfig;
use eframe::egui;
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct SettingsApp {
    config: Arc<Mutex<AppConfig>>,
    audio_manager: Arc<AudioManager>,
    devices: Vec<crate::audio::AudioDevice>,
    headphone_device_id: String,
    speaker_device_id: String,
    switch_hotkey: String,
    start_with_windows: bool,
    show_gui_on_startup: bool,
    minimize_to_tray_on_close: bool,
    tray_tooltip: String,
}

impl SettingsApp {
    pub fn new(
        config: Arc<Mutex<AppConfig>>,
        audio_manager: Arc<AudioManager>,
    ) -> Self {
        let devices = audio_manager.get_audio_devices().unwrap_or_default();
        let config_guard = config.blocking_lock();
        
        Self {
            config: config.clone(),
            audio_manager,
            devices,
            headphone_device_id: config_guard.audio.headphone_device_id.clone().unwrap_or_default(),
            speaker_device_id: config_guard.audio.speaker_device_id.clone().unwrap_or_default(),
            switch_hotkey: config_guard.audio.switch_hotkey.clone(),
            start_with_windows: config_guard.start_with_windows,
            show_gui_on_startup: config_guard.show_gui_on_startup,
            minimize_to_tray_on_close: config_guard.minimize_to_tray_on_close,
            tray_tooltip: config_guard.tray_tooltip.clone(),
        }
    }
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("GarnetsTool 设置");
            ui.separator();

            ui.collapsing("音频设备设置", |ui| {
                ui.label("选择耳机设备:");
                egui::ComboBox::from_label("")
                    .selected_text(if self.headphone_device_id.is_empty() {
                        "未选择"
                    } else {
                        self.devices
                            .iter()
                            .find(|d| d.id == self.headphone_device_id)
                            .map(|d| d.name.as_str())
                            .unwrap_or("未找到设备")
                    })
                    .show_ui(ui, |ui| {
                        for device in &self.devices {
                            ui.selectable_value(
                                &mut self.headphone_device_id,
                                device.id.clone(),
                                &device.name,
                            );
                        }
                    });

                ui.label("选择扬声器设备:");
                egui::ComboBox::from_label("")
                    .selected_text(if self.speaker_device_id.is_empty() {
                        "未选择"
                    } else {
                        self.devices
                            .iter()
                            .find(|d| d.id == self.speaker_device_id)
                            .map(|d| d.name.as_str())
                            .unwrap_or("未找到设备")
                    })
                    .show_ui(ui, |ui| {
                        for device in &self.devices {
                            ui.selectable_value(
                                &mut self.speaker_device_id,
                                device.id.clone(),
                                &device.name,
                            );
                        }
                    });

                ui.horizontal(|ui| {
                    ui.label("切换热键:");
                    ui.text_edit_singleline(&mut self.switch_hotkey);
                });
            });

            ui.separator();

            ui.collapsing("常规设置", |ui| {
                ui.checkbox(&mut self.start_with_windows, "开机自启");
                ui.checkbox(&mut self.show_gui_on_startup, "启动时显示设置窗口");
                ui.checkbox(&mut self.minimize_to_tray_on_close, "关闭时最小化到托盘");
                
                ui.horizontal(|ui| {
                    ui.label("托盘提示:");
                    ui.text_edit_singleline(&mut self.tray_tooltip);
                });
            });

            ui.separator();

            if ui.button("保存设置").clicked() {
                let mut config = self.config.blocking_lock();
                
                config.audio.headphone_device_id = if self.headphone_device_id.is_empty() {
                    None
                } else {
                    Some(self.headphone_device_id.clone())
                };
                
                config.audio.speaker_device_id = if self.speaker_device_id.is_empty() {
                    None
                } else {
                    Some(self.speaker_device_id.clone())
                };
                
                config.audio.switch_hotkey = self.switch_hotkey.clone();
                config.start_with_windows = self.start_with_windows;
                config.show_gui_on_startup = self.show_gui_on_startup;
                config.minimize_to_tray_on_close = self.minimize_to_tray_on_close;
                config.tray_tooltip = self.tray_tooltip.clone();
                
                if let Err(e) = config.save() {
                    eprintln!("保存配置失败: {}", e);
                }
            }
        });
    }
}

pub fn run_settings_gui(
    config: Arc<Mutex<AppConfig>>,
    audio_manager: Arc<AudioManager>,
) -> Result<(), Box<dyn std::error::Error>> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "GarnetsTool 设置",
        options,
        Box::new(|_cc| Ok(Box::new(SettingsApp::new(config, audio_manager)))),
    )?;

    Ok(())
}