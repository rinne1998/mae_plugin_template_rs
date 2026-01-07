//! 使用微步在线 API 查询文件信誉报告

use mae_plugin::{mae_plugin_export, MaePlugin, IMAE};
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;

mod gui;
mod api;

// 全局通道用于向已运行的 GUI 发送新数据
static GUI_SENDER: OnceLock<Sender<SampleInfo>> = OnceLock::new();

/// 样本信息结构体
#[derive(Clone, Default)]
pub struct SampleInfo {
    pub file_name: String,
    pub file_md5: String,
    pub file_sha1: String,
    pub file_sha256: String,
    pub file_size: u32,
    pub file_type: String,
    pub mae_version: i32,
    pub plugin_dir: String,
}

/// ThreatBook 查询插件
#[derive(Default)]
pub struct ThreatBookPlugin;

impl MaePlugin for ThreatBookPlugin {
    fn version(&self) -> i32 {
        1
    }

    fn name(&self) -> &str {
        "ThreatBook_FileReport"
    }

    fn author(&self) -> &str {
        "MAE Plugin Developer"
    }

    fn entrypoint(&self, mae: &IMAE) -> bool {
        log_debug("ThreatBookPlugin entrypoint called");
        
        // Pin the DLL to prevent unloading
        pin_dll();

        let mut info = SampleInfo::default();
        info.mae_version = mae.get_version();
        
        // 获取插件目录路径（用于保存 API Key）
        info.plugin_dir = get_plugin_dir();

        if let Some(base) = mae.get_sample_base_info() {
            info.file_name = base.get_file_name();
            info.file_md5 = base.get_md5();
            info.file_size = base.file_size;
            info.file_type = base.get_file_type();
        }

        if let Some(ext) = mae.get_sample_ext_info() {
            info.file_sha1 = ext.get_sha1();
            info.file_sha256 = ext.get_sha256();
        }

        // 检查 GUI 是否已经在运行
        if let Some(sender) = GUI_SENDER.get() {
            log_debug("GUI already running, sending new data");
            if sender.send(info).is_ok() {
                log_debug("New data sent to existing GUI");
            } else {
                log_debug("Failed to send data - GUI may have closed");
            }
            return true;
        }

        // 首次启动 GUI
        let (tx, rx) = mpsc::channel();
        
        if GUI_SENDER.set(tx).is_err() {
            log_debug("Another thread already initialized GUI");
            return true;
        }

        std::thread::spawn(move || {
            log_debug("ThreatBookPlugin thread started");
            let result = std::panic::catch_unwind(|| {
                gui::run_gui(info, rx);
            });
            match result {
                Ok(_) => log_debug("ThreatBookPlugin GUI finished"),
                Err(e) => {
                    let msg = if let Some(s) = e.downcast_ref::<&str>() {
                        format!("Panic: {}", s)
                    } else if let Some(s) = e.downcast_ref::<String>() {
                        format!("Panic: {}", s)
                    } else {
                        format!("Panic: Unknown (Any) - {:?}", e)
                    };
                    log_debug(&format!("ThreatBookPlugin GUI panicked: {}", msg));
                }
            }
        });

        true
    }
}

/// 获取插件所在目录
fn get_plugin_dir() -> String {
    #[cfg(windows)]
    {
        use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
        use windows::Win32::Foundation::HMODULE;
        
        unsafe {
            static DUMMY: u8 = 0;
            let mut buffer = [0u16; 260];
            
            // 获取当前模块句柄
            let mut module = HMODULE::default();
            let ptr = &DUMMY as *const u8 as *const u16;
            let pcwstr = windows::core::PCWSTR(ptr);
            
            if let Ok(_) = windows::Win32::System::LibraryLoader::GetModuleHandleExW(
                windows::Win32::System::LibraryLoader::GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS,
                pcwstr,
                &mut module,
            ) {
                let len = GetModuleFileNameW(module, &mut buffer);
                if len > 0 {
                    let path = String::from_utf16_lossy(&buffer[..len as usize]);
                    if let Some(pos) = path.rfind('\\') {
                        return path[..pos].to_string();
                    }
                }
            }
        }
    }
    String::new()
}

#[cfg(windows)]
fn pin_dll() {
    use windows::Win32::System::LibraryLoader::{
        GetModuleHandleExW, GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN,
    };
    use windows::Win32::Foundation::HMODULE;

    unsafe {
        static DUMMY: u8 = 0;
        let mut module = HMODULE::default();
        let ptr = &DUMMY as *const u8 as *const u16;
        let pcwstr = windows::core::PCWSTR(ptr);
        match GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN,
            pcwstr,
            &mut module,
        ) {
            Ok(_) => log_debug(&format!("DLL pinned successfully. Handle: {:?}", module)),
            Err(e) => log_debug(&format!("Failed to pin DLL: {}", e)),
        }
    }
}

#[cfg(not(windows))]
fn pin_dll() {
    log_debug("DLL pinning skipped (not windows)");
}

fn log_debug(msg: &str) {
    use std::fs::OpenOptions;
    use std::io::Write;
    
    let mut path = std::env::temp_dir();
    path.push("mae_plugin_threatbook_debug.log");
    
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", msg);
    }
}

mae_plugin_export!(ThreatBookPlugin, ThreatBookPlugin::default());
