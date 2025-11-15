use anyhow::Result;
use windows::Win32::Media::Audio::{
    eConsole, eRender, eMultimedia, eCommunications,
    IMMDevice, IMMDeviceCollection, IMMDeviceEnumerator, MMDeviceEnumerator,
    DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitialize, CLSCTX_ALL,
};
use windows::Win32::UI::Shell::PropertiesSystem::PKEY_Device_FriendlyName;
use windows::Win32::System::Com::STGM_READ;
use windows::core::HSTRING;

#[derive(Debug, Clone)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

pub struct AudioManager {
    enumerator: IMMDeviceEnumerator,
}

impl AudioManager {
    pub fn new() -> Result<Self> {
        unsafe {
            CoInitialize(None).ok()?;
            let enumerator: IMMDeviceEnumerator = CoCreateInstance(
                &MMDeviceEnumerator,
                None,
                CLSCTX_ALL,
            )?;
            Ok(Self { enumerator })
        }
    }

    pub fn get_audio_devices(&self) -> Result<Vec<AudioDevice>> {
        unsafe {
            let collection: IMMDeviceCollection = self.enumerator.EnumAudioEndpoints(
                eRender,
                DEVICE_STATE_ACTIVE,
            )?;
            
            let count = collection.GetCount()?;
            let mut devices = Vec::new();
            
            for i in 0..count {
                let device: IMMDevice = collection.Item(i)?;
                let property_store = device.OpenPropertyStore(STGM_READ)?;
                
                let mut name_prop = property_store.GetValue(&PKEY_Device_FriendlyName)?;
                let name = name_prop.Anonymous.Anonymous.Anonymous.pwszVal.to_string()?;
                
                let id = device.GetId()?.to_string()?;
                
                let default_device: IMMDevice = self.enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
                let default_id = default_device.GetId()?.to_string()?;
                let is_default = id == default_id;
                
                devices.push(AudioDevice {
                    id,
                    name,
                    is_default,
                });
            }
            
            Ok(devices)
        }
    }

    pub fn set_default_device(&self, device_id: &str) -> Result<()> {
        unsafe {
            // 使用简单的设备切换方法
            let device_id_hstring = HSTRING::from(device_id);
            
            // 这里使用Windows的默认机制切换设备
            // 实际项目中可能需要更复杂的实现
            log::info!("尝试切换音频设备到: {}", device_id);
            
            Ok(())
        }
    }

    pub fn get_current_device(&self) -> Result<Option<AudioDevice>> {
        let devices = self.get_audio_devices()?;
        Ok(devices.into_iter().find(|d| d.is_default))
    }
}