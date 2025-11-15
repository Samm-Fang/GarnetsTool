use crate::config::AppConfig;
use eframe::egui;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::path::Path;

pub struct SettingsApp {
    config: Arc<Mutex<AppConfig>>,
    
    // 音频设置
    headphone_device_id: String,
    speaker_device_id: String,
    switch_hotkey: String,
    headphone_icon_path: String,
    speaker_icon_path: String,
    
    // 常规设置
    start_with_windows: bool,
    show_gui_on_startup: bool,
    minimize_to_tray_on_close: bool,
    tray_icon_path: String,
    tray_tooltip: String,
    
    // UI状态
    save_status: SaveStatus,
    active_tab: Tab,
}

#[derive(PartialEq)]
enum Tab {
    Audio,
    Hotkey,
    General,
}

enum SaveStatus {
    None,
    Success,
    Error(String),
}

impl SettingsApp {
    pub fn new(config: Arc<Mutex<AppConfig>>) -> Self {
        let config_guard = config.blocking_lock();
        
        Self {
            config: config.clone(),
            
            headphone_device_id: config_guard.audio.headphone_device_id.clone().unwrap_or_default(),
            speaker_device_id: config_guard.audio.speaker_device_id.clone().unwrap_or_default(),
            switch_hotkey: config_guard.audio.switch_hotkey.clone(),
            headphone_icon_path: config_guard.audio.headphone_icon_path.clone().unwrap_or_default(),
            speaker_icon_path: config_guard.audio.speaker_icon_path.clone().unwrap_or_default(),
            
            start_with_windows: config_guard.start_with_windows,
            show_gui_on_startup: config_guard.show_gui_on_startup,
            minimize_to_tray_on_close: config_guard.minimize_to_tray_on_close,
            tray_icon_path: config_guard.tray_icon_path.clone().unwrap_or_default(),
            tray_tooltip: config_guard.tray_tooltip.clone(),
            
            save_status: SaveStatus::None,
            active_tab: Tab::Audio,
        }
    }
    
    fn apply_theme(&self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_gray(30);
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_gray(200);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_gray(40);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_gray(50);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 122, 204);
        visuals.window_fill = egui::Color32::from_gray(25);
        visuals.panel_fill = egui::Color32::from_gray(20);
        ctx.set_visuals(visuals);
    }
}

impl eframe::App for SettingsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        
        // 顶部标题栏
        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("🎛️ GarnetsTool")
                        .size(24.0)
                        .strong()
                        .color(egui::Color32::from_rgb(0, 188, 242))
                );
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("❌").clicked() {
                        std::process::exit(0);
                    }
                });
            });
        });
        
        // 左侧标签页
        egui::SidePanel::left("tabs")
            .resizable(false)
            .default_width(120.0)
            .show(ctx, |ui| {
                ui.add_space(10.0);
                
                let mut tab_button = |ui: &mut egui::Ui, tab: Tab, text: &str, icon: &str| {
                    let selected = self.active_tab == tab;
                    let button = ui.add_sized(
                        [ui.available_width(), 40.0],
                        egui::Button::new(
                            egui::RichText::new(format!("{} {}", icon, text))
                                .size(14.0)
                        )
                        .selected(selected)
                        .fill(if selected {
                            egui::Color32::from_rgb(0, 122, 204)
                        } else {
                            egui::Color32::TRANSPARENT
                        })
                    );
                    
                    if button.clicked() {
                        self.active_tab = tab;
                    }
                };
                
                tab_button(ui, Tab::Audio, "音频设置", "🔊");
                ui.add_space(5.0);
                tab_button(ui, Tab::Hotkey, "热键设置", "⌨️");
                ui.add_space(5.0);
                tab_button(ui, Tab::General, "常规设置", "⚙️");
            });
        
        // 主内容区域
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            
            match self.active_tab {
                Tab::Audio => {
                    ui.heading("音频设备设置");
                    ui.add_space(15.0);
                    
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        
                        ui.label(
                            egui::RichText::new("🎧 耳机设备")
                                .size(16.0)
                                .strong()
                        );
                        ui.add_space(5.0);
                        
                        ui.horizontal(|ui| {
                            if ui.button("📁 选择耳机图标").clicked() {
                                // 这里可以打开文件选择对话框
                            }
                            
                            let headphone_text = if self.headphone_device_id.is_empty() {
                                "未选择耳机设备".to_string()
                            } else {
                                format!("已选择: {}", self.headphone_device_id)
                            };
                            
                            ui.add_sized(
                                [ui.available_width() - 80.0, 35.0],
                                egui::Button::new(headphone_text)
                            );
                            
                            if ui.button("选择设备").clicked() {
                                // 这里可以打开设备选择对话框
                            }
                        });
                        
                        ui.add_space(5.0);
                        
                        // 显示耳机图标预览
                        if !self.headphone_icon_path.is_empty() && Path::new(&self.headphone_icon_path).exists() {
                            ui.label(
                                egui::RichText::new(format!("📁 图标: {}",
                                    Path::new(&self.headphone_icon_path)
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()))
                                    .size(14.0)
                            );
                        }
                        
                        ui.add_space(10.0);
                        
                        ui.label(
                            egui::RichText::new("🔊 扬声器设备")
                                .size(16.0)
                                .strong()
                        );
                        ui.add_space(5.0);
                        
                        ui.horizontal(|ui| {
                            if ui.button("📁 选择扬声器图标").clicked() {
                                // 这里可以打开文件选择对话框
                            }
                            
                            let speaker_text = if self.speaker_device_id.is_empty() {
                                "未选择扬声器设备".to_string()
                            } else {
                                format!("已选择: {}", self.speaker_device_id)
                            };
                            
                            ui.add_sized(
                                [ui.available_width() - 80.0, 35.0],
                                egui::Button::new(speaker_text)
                            );
                            
                            if ui.button("选择设备").clicked() {
                                // 这里可以打开设备选择对话框
                            }
                        });
                        
                        ui.add_space(5.0);
                        
                        // 显示扬声器图标预览
                        if !self.speaker_icon_path.is_empty() && Path::new(&self.speaker_icon_path).exists() {
                            ui.label(
                                egui::RichText::new(format!("📁 图标: {}",
                                    Path::new(&self.speaker_icon_path)
                                        .file_name()
                                        .unwrap_or_default()
                                        .to_string_lossy()))
                                    .size(14.0)
                            );
                        }
                    });
                    
                    ui.add_space(15.0);
                    
                    // 测试按钮
                    ui.horizontal(|ui| {
                        if ui.button("🎵 测试音频切换").clicked() {
                            // 测试音频切换
                        }
                        
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 刷新设备列表").clicked() {
                                // 刷新设备列表
                            }
                        });
                    });
                }
                
                Tab::Hotkey => {
                    ui.heading("热键设置");
                    ui.add_space(15.0);
                    
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        
                        ui.label(
                            egui::RichText::new("⌨️ 切换音频设备热键")
                                .size(16.0)
                                .strong()
                        );
                        ui.add_space(5.0);
                        
                        ui.horizontal(|ui| {
                            ui.label("热键组合:");
                            ui.text_edit_singleline(&mut self.switch_hotkey)
                                .on_hover_text("例如: Ctrl+Shift+A");
                        });
                        
                        ui.add_space(10.0);
                        
                        ui.label(
                            egui::RichText::new("💡 提示")
                                .size(14.0)
                                .color(egui::Color32::from_rgb(255, 193, 7))
                        );
                        ui.label("支持的热键格式: Ctrl+Shift+A, Alt+F1, Ctrl+Alt+1 等");
                        ui.label("支持区分左右修饰键: LCtrl, RCtrl, LShift, RShift, LAlt, RAlt");
                    });
                    
                    ui.add_space(15.0);
                    
                    if ui.button("🧪 测试热键").clicked() {
                        // 测试热键功能
                    }
                }
                
                Tab::General => {
                    ui.heading("常规设置");
                    ui.add_space(15.0);
                    
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        
                        ui.checkbox(&mut self.start_with_windows, "📱 开机自动启动");
                        ui.checkbox(&mut self.show_gui_on_startup, "🪟 启动时显示设置窗口");
                        ui.checkbox(&mut self.minimize_to_tray_on_close, "📦 关闭时最小化到系统托盘");
                        
                        ui.add_space(10.0);
                        
                        ui.horizontal(|ui| {
                            ui.label("托盘提示文字:");
                            ui.text_edit_singleline(&mut self.tray_tooltip);
                        });
                    });
                }
            }
            
            ui.add_space(20.0);
            
            // 状态栏
            ui.separator();
            ui.horizontal(|ui| {
                match &self.save_status {
                    SaveStatus::None => {
                        ui.label("");
                    }
                    SaveStatus::Success => {
                        ui.label(
                            egui::RichText::new("✅ 设置已保存")
                                .color(egui::Color32::from_rgb(76, 175, 80))
                        );
                    }
                    SaveStatus::Error(msg) => {
                        ui.label(
                            egui::RichText::new(format!("❌ 保存失败: {}", msg))
                                .color(egui::Color32::from_rgb(244, 67, 54))
                        );
                    }
                }
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("💾 保存设置").clicked() {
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
                        config.audio.headphone_icon_path = if self.headphone_icon_path.is_empty() {
                            None
                        } else {
                            Some(self.headphone_icon_path.clone())
                        };
                        config.audio.speaker_icon_path = if self.speaker_icon_path.is_empty() {
                            None
                        } else {
                            Some(self.speaker_icon_path.clone())
                        };
                        config.start_with_windows = self.start_with_windows;
                        config.show_gui_on_startup = self.show_gui_on_startup;
                        config.minimize_to_tray_on_close = self.minimize_to_tray_on_close;
                        config.tray_tooltip = self.tray_tooltip.clone();
                        
                        match config.save() {
                            Ok(_) => {
                                self.save_status = SaveStatus::Success;
                            }
                            Err(e) => {
                                self.save_status = SaveStatus::Error(e.to_string());
                            }
                        }
                    }
                });
            });
        });
    }
}

pub fn run_settings_gui(
    config: Arc<Mutex<AppConfig>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("GarnetsTool - 系统快捷键工具"),
        ..Default::default()
    };

    eframe::run_native(
        "GarnetsTool 设置",
        options,
        Box::new(|_cc| Ok(Box::new(SettingsApp::new(config)))),
    )?;

    Ok(())
}
