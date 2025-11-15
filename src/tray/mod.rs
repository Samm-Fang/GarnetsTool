use anyhow::Result;
use tray_item::TrayItem;
use std::path::Path;

pub struct TrayManager {
    tray: TrayItem,
}

impl TrayManager {
    pub fn new(
        tooltip: &str,
        icon_path: Option<&str>,
        on_left_click: impl Fn() + Send + 'static,
    ) -> Result<Self> {
        // 使用默认图标，避免资源加载问题
        let icon_source = tray_item::IconSource::Resource("");

        let mut tray = TrayItem::new(tooltip, icon_source)?;
        
        // 添加右键菜单
        tray.add_menu_item("设置", || {
            // 打开设置窗口
            std::process::Command::new(std::env::current_exe().unwrap())
                .arg("--settings")
                .spawn()
                .ok();
        })?;
        
        tray.add_menu_item("退出", || {
            std::process::exit(0);
        })?;
        
        // tray-item crate 不支持设置左键点击回调
        // 这里记录日志，实际项目中需要使用其他托盘库
        log::warn!("tray-item crate 不支持设置左键点击回调");
        
        Ok(Self { tray })
    }

    pub fn update_icon(&mut self, icon_path: &str) -> Result<()> {
        // tray-item crate 不支持动态更新图标
        // 这里记录日志，实际项目中需要使用其他托盘库
        if Path::new(icon_path).exists() {
            log::warn!("tray-item crate 不支持动态更新托盘图标: {}", icon_path);
        } else {
            log::warn!("图标文件不存在: {}", icon_path);
        }
        Ok(())
    }

    pub fn set_tooltip(&mut self, tooltip: &str) -> Result<()> {
        // tray-item crate 不支持动态更新提示文本
        // 这里记录日志，实际项目中需要使用其他托盘库
        log::warn!("tray-item crate 不支持动态更新托盘提示: {}", tooltip);
        Ok(())
    }
}