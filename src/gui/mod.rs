use crate::config::AppConfig;
use crate::audio::{AudioManager, AudioDevice};
use crate::autostart::AutostartManager;
use eframe::egui;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::path::Path;
use log::{info, error, warn};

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
    
    // 设备选择对话框状态
    show_device_dialog: bool,
    device_dialog_for_headphone: bool,
    available_devices: Vec<AudioDevice>,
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
            
            show_device_dialog: false,
            device_dialog_for_headphone: true,
            available_devices: Vec::new(),
        }
    }
    
    fn apply_theme(&self, ctx: &egui::Context) {
        let mut visuals = egui::Visuals::dark();
        
        // 现代深色主题配色
        visuals.window_fill = egui::Color32::from_rgb(24, 24, 27);
        visuals.panel_fill = egui::Color32::from_rgb(32, 32, 35);
        visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(45, 45, 48);
        visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(60, 60, 65);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(80, 80, 85);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(0, 122, 255);
        
        // 文本颜色
        visuals.widgets.noninteractive.fg_stroke.color = egui::Color32::from_rgb(230, 230, 230);
        
        // 边框和圆角
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 70, 75));
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(100, 100, 105));
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 122, 255));
        visuals.window_rounding = egui::Rounding::same(8.0);
        visuals.button_frame = true;
        
        // 选择框样式
        visuals.selection.bg_fill = egui::Color32::from_rgb(0, 122, 255);
        visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(0, 100, 200));
        
        ctx.set_visuals(visuals);
    }
    
    fn get_audio_devices(&self) -> Result<Vec<AudioDevice>, Box<dyn std::error::Error>> {
        let manager = AudioManager::new()?;
        Ok(manager.get_audio_devices()?)
    }
    
    fn show_device_selection_dialog(&mut self, devices: Vec<AudioDevice>, for_headphone: bool) {
        self.available_devices = devices;
        self.device_dialog_for_headphone = for_headphone;
        self.show_device_dialog = true;
    }
    
    fn test_audio_switch(&self) {
        log::info!("测试音频切换功能");
        // 这里可以添加音频切换测试逻辑
        // 例如：切换到下一个可用设备
    }
    
    fn refresh_audio_devices(&self) {
        log::info!("刷新音频设备列表");
        // 这里可以添加刷新设备列表的逻辑
    }
    
    fn test_hotkey(&self) {
        log::info!("测试热键功能: {}", self.switch_hotkey);
        // 这里可以添加热键测试逻辑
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
                    
                    egui::Frame::dark_canvas(ui.style())
                        .fill(egui::Color32::from_rgb(40, 40, 45))
                        .rounding(egui::Rounding::same(12.0))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 65)))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("🎧 耳机设备")
                                        .size(18.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(0, 188, 242))
                                );
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add(egui::Spinner::new().size(16.0));
                                    ui.label(egui::RichText::new("已连接").color(egui::Color32::from_rgb(76, 175, 80)));
                                });
                            });
                            
                            ui.add_space(10.0);
                        
                            // 设备选择区域
                            ui.horizontal(|ui| {
                                if ui.button("📁 选择图标").clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("图标文件", &["ico", "png", "jpg", "jpeg"])
                                        .pick_file() {
                                        self.headphone_icon_path = path.to_string_lossy().to_string();
                                    }
                                }
                                
                                let device_text = if self.headphone_device_id.is_empty() {
                                    "点击选择音频设备".to_string()
                                } else {
                                    format!("✅ {}", self.headphone_device_id.split('{').next().unwrap_or("已选择设备"))
                                };
                                
                                if ui.add_sized(
                                    [ui.available_width() - 80.0, 40.0],
                                    egui::Button::new(
                                        egui::RichText::new(device_text)
                                            .size(14.0)
                                    )
                                    .fill(if self.headphone_device_id.is_empty() {
                                        egui::Color32::from_rgb(60, 60, 65)
                                    } else {
                                        egui::Color32::from_rgb(0, 122, 255)
                                    })
                                ).clicked() {
                                    if let Ok(devices) = self.get_audio_devices() {
                                        self.show_device_selection_dialog(devices, true);
                                    }
                                }
                                
                                if ui.button("🔄").on_hover_text("刷新设备列表").clicked() {
                                    if let Ok(devices) = self.get_audio_devices() {
                                        self.show_device_selection_dialog(devices, true);
                                    }
                                }
                            });
                            
                            ui.add_space(8.0);
                            
                            // 图标预览
                            if !self.headphone_icon_path.is_empty() && Path::new(&self.headphone_icon_path).exists() {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("📁").size(16.0));
                                    ui.label(
                                        egui::RichText::new(format!("图标: {}",
                                            Path::new(&self.headphone_icon_path)
                                                .file_name()
                                                .unwrap_or_default()
                                                .to_string_lossy()))
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(180))
                                    );
                                });
                            }
                        });
                        
                        ui.add_space(20.0);
                        
                        // 扬声器设备卡片
                        egui::Frame::dark_canvas(ui.style())
                            .fill(egui::Color32::from_rgb(40, 40, 45))
                            .rounding(egui::Rounding::same(12.0))
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 65)))
                            .inner_margin(egui::Margin::same(16.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new("🔊 扬声器设备")
                                            .size(18.0)
                                            .strong()
                                            .color(egui::Color32::from_rgb(255, 152, 0))
                                    );
                                    
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new("就绪").color(egui::Color32::from_gray(150)));
                                    });
                                });
                                
                                ui.add_space(10.0);
                        
                                // 设备选择区域
                                ui.horizontal(|ui| {
                                    if ui.button("📁 选择图标").clicked() {
                                        if let Some(path) = rfd::FileDialog::new()
                                            .add_filter("图标文件", &["ico", "png", "jpg", "jpeg"])
                                            .pick_file() {
                                            self.speaker_icon_path = path.to_string_lossy().to_string();
                                        }
                                    }
                                    
                                    let device_text = if self.speaker_device_id.is_empty() {
                                        "点击选择音频设备".to_string()
                                    } else {
                                        format!("✅ {}", self.speaker_device_id.split('{').next().unwrap_or("已选择设备"))
                                    };
                                    
                                    if ui.add_sized(
                                        [ui.available_width() - 80.0, 40.0],
                                        egui::Button::new(
                                            egui::RichText::new(device_text)
                                                .size(14.0)
                                        )
                                        .fill(if self.speaker_device_id.is_empty() {
                                            egui::Color32::from_rgb(60, 60, 65)
                                        } else {
                                            egui::Color32::from_rgb(255, 152, 0)
                                        })
                                    ).clicked() {
                                        if let Ok(devices) = self.get_audio_devices() {
                                            self.show_device_selection_dialog(devices, false);
                                        }
                                    }
                                    
                                    if ui.button("🔄").on_hover_text("刷新设备列表").clicked() {
                                        if let Ok(devices) = self.get_audio_devices() {
                                            self.show_device_selection_dialog(devices, false);
                                        }
                                    }
                                });
                                
                                ui.add_space(8.0);
                                
                                // 图标预览
                                if !self.speaker_icon_path.is_empty() && Path::new(&self.speaker_icon_path).exists() {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("📁").size(16.0));
                                        ui.label(
                                            egui::RichText::new(format!("图标: {}",
                                                Path::new(&self.speaker_icon_path)
                                                    .file_name()
                                                    .unwrap_or_default()
                                                    .to_string_lossy()))
                                                .size(13.0)
                                                .color(egui::Color32::from_gray(180))
                                        );
                                    });
                                }
                            });
                    
                    ui.add_space(15.0);
                    
                    // 测试按钮
                    ui.horizontal(|ui| {
                        if ui.button("🎵 测试音频切换").clicked() {
                            self.test_audio_switch();
                        }
                        
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 刷新设备列表").clicked() {
                                self.refresh_audio_devices();
                            }
                        });
                    });
                }
                
                Tab::Hotkey => {
                    ui.heading("热键设置");
                    ui.add_space(15.0);
                    
                    egui::Frame::dark_canvas(ui.style())
                        .fill(egui::Color32::from_rgb(40, 40, 45))
                        .rounding(egui::Rounding::same(12.0))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 65)))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            
                            ui.label(
                                egui::RichText::new("⌨️ 全局热键设置")
                                    .size(18.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(156, 39, 176))
                            );
                            
                            ui.add_space(15.0);
                            
                            // 热键输入区域
                            egui::Frame::dark_canvas(ui.style())
                                .fill(egui::Color32::from_rgb(50, 50, 55))
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::same(12.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("快捷键:")
                                                .size(14.0)
                                                .strong()
                                        );
                                        
                                        ui.add_sized(
                                            [200.0, 35.0],
                                            egui::TextEdit::singleline(&mut self.switch_hotkey)
                                                .hint_text("Ctrl+Shift+A")
                                                .font(egui::FontId::monospace(14.0))
                                        );
                                        
                                        let button = ui.button("🎯 录制");
                                        if button.hovered() {
                                            ui.label("点击录制热键");
                                        }
                                        if button.clicked() {
                                            // 这里可以添加热键录制功能
                                        }
                                    });
                                });
                            
                            ui.add_space(15.0);
                            
                            // 提示信息
                            egui::Frame::dark_canvas(ui.style())
                                .fill(egui::Color32::from_rgb(45, 45, 50))
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::same(12.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("💡")
                                                .size(16.0)
                                                .color(egui::Color32::from_rgb(255, 193, 7))
                                        );
                                        ui.label(
                                            egui::RichText::new("使用提示")
                                                .size(14.0)
                                                .strong()
                                                .color(egui::Color32::from_rgb(255, 193, 7))
                                        );
                                    });
                                    
                                    ui.add_space(5.0);
                                    ui.label(
                                        egui::RichText::new("• 支持格式: Ctrl+Shift+A, Alt+F1, Ctrl+Alt+1")
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(180))
                                    );
                                    ui.label(
                                        egui::RichText::new("• 支持左右修饰键: LCtrl, RCtrl, LShift, RShift")
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(180))
                                    );
                                    ui.label(
                                        egui::RichText::new("• 功能键: F1-F12, 数字键 0-9, 字母键 A-Z")
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(180))
                                    );
                                });
                        });
                    
                    ui.add_space(15.0);
                    
                    // 测试按钮
                    egui::Frame::dark_canvas(ui.style())
                        .fill(egui::Color32::from_rgb(40, 40, 45))
                        .rounding(egui::Rounding::same(12.0))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 65)))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if ui.button("🧪 测试热键").clicked() {
                                    self.test_hotkey();
                                }
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new("按下设置的热键来测试功能")
                                            .size(13.0)
                                            .color(egui::Color32::from_gray(150))
                                    );
                                });
                            });
                        });
                }
                
                Tab::General => {
                    ui.heading("常规设置");
                    ui.add_space(15.0);
                    
                    egui::Frame::dark_canvas(ui.style())
                        .fill(egui::Color32::from_rgb(40, 40, 45))
                        .rounding(egui::Rounding::same(12.0))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 60, 65)))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            
                            ui.label(
                                egui::RichText::new("⚙️ 应用程序设置")
                                    .size(18.0)
                                    .strong()
                                    .color(egui::Color32::from_rgb(76, 175, 80))
                            );
                            
                            ui.add_space(15.0);
                            
                            // 开关选项
                            ui.vertical(|ui| {
                                // 开机启动
                                ui.horizontal(|ui| {
                                    ui.add_sized([24.0, 24.0], egui::Checkbox::new(&mut self.start_with_windows, ""));
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("开机自动启动")
                                                .size(15.0)
                                                .strong()
                                        );
                                        ui.label(
                                            egui::RichText::new("系统启动时自动运行GarnetsTool")
                                                .size(12.0)
                                                .color(egui::Color32::from_gray(150))
                                        );
                                    });
                                });
                                
                                ui.add_space(12.0);
                                
                                // 启动时显示GUI
                                ui.horizontal(|ui| {
                                    ui.add_sized([24.0, 24.0], egui::Checkbox::new(&mut self.show_gui_on_startup, ""));
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("启动时显示设置窗口")
                                                .size(15.0)
                                                .strong()
                                        );
                                        ui.label(
                                            egui::RichText::new("启动时自动打开设置界面")
                                                .size(12.0)
                                                .color(egui::Color32::from_gray(150))
                                        );
                                    });
                                });
                                
                                ui.add_space(12.0);
                                
                                // 最小化到托盘
                                ui.horizontal(|ui| {
                                    ui.add_sized([24.0, 24.0], egui::Checkbox::new(&mut self.minimize_to_tray_on_close, ""));
                                    ui.vertical(|ui| {
                                        ui.label(
                                            egui::RichText::new("关闭时最小化到系统托盘")
                                                .size(15.0)
                                                .strong()
                                        );
                                        ui.label(
                                            egui::RichText::new("点击关闭按钮时隐藏到系统托盘")
                                                .size(12.0)
                                                .color(egui::Color32::from_gray(150))
                                        );
                                    });
                                });
                            });
                            
                            ui.add_space(20.0);
                            
                            // 托盘提示文字
                            egui::Frame::dark_canvas(ui.style())
                                .fill(egui::Color32::from_rgb(50, 50, 55))
                                .rounding(egui::Rounding::same(8.0))
                                .inner_margin(egui::Margin::same(12.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new("💬")
                                                .size(16.0)
                                        );
                                        ui.label(
                                            egui::RichText::new("托盘提示文字:")
                                                .size(14.0)
                                                .strong()
                                        );
                                    });
                                    
                                    ui.add_space(5.0);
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
                                // 处理开机自启动设置
                                match AutostartManager::is_enabled("GarnetsTool") {
                                    Ok(currently_enabled) => {
                                        if self.start_with_windows && !currently_enabled {
                                            match AutostartManager::enable("GarnetsTool", &AutostartManager::get_executable_path().unwrap_or_default()) {
                                                Ok(_) => info!("开机自启动已启用"),
                                                Err(e) => error!("启用开机自启动失败: {}", e),
                                            }
                                        } else if !self.start_with_windows && currently_enabled {
                                            match AutostartManager::disable("GarnetsTool") {
                                                Ok(_) => info!("开机自启动已禁用"),
                                                Err(e) => error!("禁用开机自启动失败: {}", e),
                                            }
                                        }
                                    }
                                    Err(e) => warn!("检查开机自启动状态失败: {}", e),
                                }
                                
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
        
        // 设备选择对话框
        if self.show_device_dialog {
            egui::Window::new("选择音频设备")
                .collapsible(false)
                .resizable(false)
                .fixed_size([500.0, 400.0])
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    // 标题区域
                    egui::Frame::dark_canvas(ui.style())
                        .fill(egui::Color32::from_rgb(40, 40, 45))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("🎵")
                                        .size(20.0)
                                );
                                ui.label(
                                    egui::RichText::new("选择音频设备")
                                        .size(18.0)
                                        .strong()
                                );
                                
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    let device_type = if self.device_dialog_for_headphone { "耳机" } else { "扬声器" };
                                    ui.label(
                                        egui::RichText::new(format!("当前选择: {}", device_type))
                                            .size(14.0)
                                            .color(egui::Color32::from_gray(180))
                                    );
                                });
                            });
                        });
                    
                    ui.add_space(15.0);
                    
                    // 设备列表
                    egui::Frame::dark_canvas(ui.style())
                        .fill(egui::Color32::from_rgb(35, 35, 40))
                        .rounding(egui::Rounding::same(8.0))
                        .inner_margin(egui::Margin::same(8.0))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("device_list")
                                .show(ui, |ui| {
                                    for (index, device) in self.available_devices.iter().enumerate() {
                                        let is_default = device.is_default;
                                        
                                        egui::Frame::dark_canvas(ui.style())
                                            .fill(if is_default {
                                                egui::Color32::from_rgb(0, 122, 255)
                                            } else {
                                                egui::Color32::from_rgb(50, 50, 55)
                                            })
                                            .rounding(egui::Rounding::same(6.0))
                                            .inner_margin(egui::Margin::same(12.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    // 设备图标
                                                    ui.label(
                                                        egui::RichText::new(if is_default { "🔊" } else { "🔈" })
                                                            .size(18.0)
                                                    );
                                                    
                                                    // 设备信息
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            egui::RichText::new(&device.name)
                                                                .size(15.0)
                                                                .strong()
                                                                .color(if is_default {
                                                                    egui::Color32::WHITE
                                                                } else {
                                                                    egui::Color32::from_rgb(230, 230, 230)
                                                                })
                                                        );
                                                        
                                                        if is_default {
                                                            ui.label(
                                                                egui::RichText::new("当前默认设备")
                                                                    .size(12.0)
                                                                    .color(egui::Color32::from_rgb(200, 200, 200))
                                                            );
                                                        }
                                                    });
                                                    
                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                        if is_default {
                                                            ui.label(
                                                                egui::RichText::new("✓")
                                                                    .size(16.0)
                                                                    .color(egui::Color32::WHITE)
                                                            );
                                                        } else {
                                                            if ui.button("选择").clicked() {
                                                                if self.device_dialog_for_headphone {
                                                                    self.headphone_device_id = device.id.clone();
                                                                } else {
                                                                    self.speaker_device_id = device.id.clone();
                                                                }
                                                                self.show_device_dialog = false;
                                                            }
                                                        }
                                                    });
                                                });
                                            });
                                        
                                        if index < self.available_devices.len() - 1 {
                                            ui.add_space(8.0);
                                        }
                                    }
                                });
                        });
                    
                    ui.add_space(15.0);
                    
                    // 底部按钮
                    ui.horizontal(|ui| {
                        if ui.button("取消").clicked() {
                            self.show_device_dialog = false;
                        }
                        
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 刷新设备").clicked() {
                                if let Ok(devices) = self.get_audio_devices() {
                                    self.available_devices = devices;
                                }
                            }
                        });
                    });
                });
        }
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
