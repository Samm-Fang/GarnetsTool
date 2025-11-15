use anyhow::Result;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

pub struct HotkeyManager {
    manager: Arc<GlobalHotKeyManager>,
    registered_hotkeys: HashMap<u32, String>,
    event_sender: mpsc::UnboundedSender<(String, HotKeyState)>,
}

impl HotkeyManager {
    pub fn new() -> Result<(Self, mpsc::UnboundedReceiver<(String, HotKeyState)>)> {
        let manager = Arc::new(GlobalHotKeyManager::new()?);
        let (event_sender, event_receiver) = mpsc::unbounded_channel();
        
        let hotkey_manager = Self {
            manager,
            registered_hotkeys: HashMap::new(),
            event_sender,
        };
        
        Ok((hotkey_manager, event_receiver))
    }

    pub fn register_hotkey(&mut self, id: u32, hotkey_str: &str, action: String) -> Result<()> {
        let hotkey = self.parse_hotkey(hotkey_str)?;
        self.manager.register(hotkey)?;
        self.registered_hotkeys.insert(id, action);
        Ok(())
    }
    pub fn unregister_hotkey(&mut self, id: u32) -> Result<()> {
        if let Some(_action) = self.registered_hotkeys.remove(&id) {
            // 注意：global-hotkey crate 目前不支持单独注销热键
            // 这里只是从我们的映射中移除
        }
        Ok(())
    }

    fn parse_hotkey(&self, hotkey_str: &str) -> Result<global_hotkey::hotkey::HotKey> {
        use global_hotkey::hotkey::{Code, HotKey, Modifiers};
        
        let parts: Vec<&str> = hotkey_str.split('+').collect();
        let mut modifiers = Modifiers::empty();
        let mut key_code = None;
        
        for part in parts {
            let part = part.trim();
            match part.to_lowercase().as_str() {
                "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
                "shift" => modifiers |= Modifiers::SHIFT,
                "alt" => modifiers |= Modifiers::ALT,
                "meta" | "win" | "windows" => modifiers |= Modifiers::META,
                "lctrl" => modifiers |= Modifiers::CONTROL,
                "rctrl" => modifiers |= Modifiers::CONTROL,
                "lshift" => modifiers |= Modifiers::SHIFT,
                "rshift" => modifiers |= Modifiers::SHIFT,
                "lalt" => modifiers |= Modifiers::ALT,
                "ralt" => modifiers |= Modifiers::ALT,
                key => {
                    key_code = Some(match key.to_uppercase().as_str() {
                        "A" => Code::KeyA,
                        "B" => Code::KeyB,
                        "C" => Code::KeyC,
                        "D" => Code::KeyD,
                        "E" => Code::KeyE,
                        "F" => Code::KeyF,
                        "G" => Code::KeyG,
                        "H" => Code::KeyH,
                        "I" => Code::KeyI,
                        "J" => Code::KeyJ,
                        "K" => Code::KeyK,
                        "L" => Code::KeyL,
                        "M" => Code::KeyM,
                        "N" => Code::KeyN,
                        "O" => Code::KeyO,
                        "P" => Code::KeyP,
                        "Q" => Code::KeyQ,
                        "R" => Code::KeyR,
                        "S" => Code::KeyS,
                        "T" => Code::KeyT,
                        "U" => Code::KeyU,
                        "V" => Code::KeyV,
                        "W" => Code::KeyW,
                        "X" => Code::KeyX,
                        "Y" => Code::KeyY,
                        "Z" => Code::KeyZ,
                        "0" => Code::Digit0,
                        "1" => Code::Digit1,
                        "2" => Code::Digit2,
                        "3" => Code::Digit3,
                        "4" => Code::Digit4,
                        "5" => Code::Digit5,
                        "6" => Code::Digit6,
                        "7" => Code::Digit7,
                        "8" => Code::Digit8,
                        "9" => Code::Digit9,
                        "F1" => Code::F1,
                        "F2" => Code::F2,
                        "F3" => Code::F3,
                        "F4" => Code::F4,
                        "F5" => Code::F5,
                        "F6" => Code::F6,
                        "F7" => Code::F7,
                        "F8" => Code::F8,
                        "F9" => Code::F9,
                        "F10" => Code::F10,
                        "F11" => Code::F11,
                        "F12" => Code::F12,
                        _ => return Err(anyhow::anyhow!("不支持的热键: {}", key)),
                    });
                }
            }
        }
        
        let key_code = key_code.ok_or_else(|| anyhow::anyhow!("未指定热键"))?;
        Ok(HotKey::new(Some(modifiers), key_code))
    }

    pub fn start_event_listener(&self) -> Result<()> {
        let event_sender = self.event_sender.clone();
        let registered_hotkeys = self.registered_hotkeys.clone();
        
        std::thread::spawn(move || {
            let receiver = GlobalHotKeyEvent::receiver();
            
            while let Ok(event) = receiver.recv() {
                if let Some(action) = registered_hotkeys.get(&event.id) {
                    let _ = event_sender.send((action.clone(), event.state));
                }
            }
        });
        
        Ok(())
    }
}