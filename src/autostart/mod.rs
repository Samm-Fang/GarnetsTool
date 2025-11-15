use anyhow::Result;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteKeyValueW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_ALL_ACCESS, REG_SZ,
};
use windows::core::HSTRING;

pub struct AutostartManager;

impl AutostartManager {
    pub fn enable(app_name: &str, app_path: &str) -> Result<()> {
        unsafe {
            let key_path = HSTRING::from("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
            let app_name_hstring = HSTRING::from(app_name);
            let app_path_hstring = HSTRING::from(app_path);

            let mut hkey: HKEY = Default::default();
            RegCreateKeyW(
                HKEY_CURRENT_USER,
                &key_path,
                &mut hkey,
            ).ok();

            let app_path_bytes: Vec<u8> = app_path_hstring
                .as_wide()
                .iter()
                .flat_map(|&c| c.to_le_bytes())
                .chain(std::iter::once(0).chain(std::iter::once(0))) // 添加空终止符
                .collect();
            
            RegSetValueExW(
                hkey,
                &app_name_hstring,
                0,
                REG_SZ,
                Some(&app_path_bytes),
            )?;

            RegCloseKey(hkey).ok();
            Ok(())
        }
    }

    pub fn disable(app_name: &str) -> Result<()> {
        unsafe {
            let key_path = HSTRING::from("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
            let app_name_hstring = HSTRING::from(app_name);

            let mut hkey: HKEY = Default::default();
            RegCreateKeyW(
                HKEY_CURRENT_USER,
                &key_path,
                &mut hkey,
            )?;

            RegDeleteKeyValueW(hkey, None, &app_name_hstring).ok();

            RegCloseKey(hkey).ok();
            Ok(())
        }
    }

    pub fn is_enabled(app_name: &str) -> Result<bool> {
        unsafe {
            let key_path = HSTRING::from("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
            let app_name_hstring = HSTRING::from(app_name);

            let mut hkey: HKEY = Default::default();
            RegCreateKeyW(
                HKEY_CURRENT_USER,
                &key_path,
                &mut hkey,
            )?;

            let mut buffer = vec![0u16; 1024];
            let mut buffer_size = (buffer.len() * 2) as u32;

            let result = windows::Win32::System::Registry::RegQueryValueExW(
                hkey,
                &app_name_hstring,
                None,
                None,
                Some(buffer.as_mut_ptr() as *mut u8),
                Some(&mut buffer_size),
            );

            RegCloseKey(hkey).ok();

            Ok(result.is_ok())
        }
    }

    pub fn get_executable_path() -> Result<String> {
        let exe_path = std::env::current_exe()?;
        Ok(exe_path.to_string_lossy().to_string())
    }
}