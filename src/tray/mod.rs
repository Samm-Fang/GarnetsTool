use anyhow::Result;
use tray_item::TrayItem;
use std::path::Path;

pub struct TrayManager {
    tray: TrayItem,
}

impl TrayManager {
    pub fn new(
        _tooltip: &str,
        _icon_path: Option<&str>,
        _on_left_click: impl Fn() + Send + 'static,
    ) -> Result<Self> {
        // 使用默认图标，避免生命周期问题
        let mut tray = TrayItem::new("GarnetsTool", tray_item::IconSource::Resource("icons/icon.ico"))?;
        
        // 添加右键菜单
        tray.add_menu_item("设置", || {
            // 打开设置窗口
            // 实际项目中需要实现打开设置窗口的逻辑
        })?;
        
        tray.add_menu_item("退出", || {
            std::process::exit(0);
        })?;
        
        Ok(Self { tray })
    }

    pub fn update_icon(&mut self, _icon_path: &str) -> Result<()> {
        // 动态更改托盘图标
        // 注意：tray-item crate 不支持动态更改图标
        // 实际项目中可能需要使用 windows crate 直接实现
        Ok(())
    }

    pub fn set_tooltip(&mut self, _tooltip: &str) -> Result<()> {
        // 注意：tray-item crate 不支持动态更改提示文本
        Ok(())
    }
}