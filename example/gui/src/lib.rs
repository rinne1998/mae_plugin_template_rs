//! 示例插件 - 使用 egui 显示样本信息

use mae_plugin::{mae_plugin_export, MaePlugin, IMAE};
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;

mod gui;

// 全局通道用于向已运行的 GUI 发送新数据
static GUI_SENDER: OnceLock<Sender<SampleInfo>> = OnceLock::new();

/// 样本信息结构体
#[derive(Clone, Default)]
pub struct SampleInfo {
    pub file_name: String,
    pub file_md5: String,
    pub file_size: u32,
    pub file_type: String,
    pub pe_compiler: String,
    pub pe_linker: String,
    pub pe_protecter: String,
    pub pe_time: String,
    pub file_sha1: String,
    pub file_sha256: String,
    pub mae_version: i32,
}

/// GUI 插件 (egui 版本)
#[derive(Default)]
pub struct EguiPlugin;

impl MaePlugin for EguiPlugin {
    fn version(&self) -> i32 {
        1
    }

    fn name(&self) -> &str {
        "SampleInfoViewer_egui"
    }

    fn author(&self) -> &str {
        "MAE Plugin Developer"
    }

    fn entrypoint(&self, mae: &IMAE) -> bool {
        log_debug("EguiPlugin entrypoint called");
        
        // Pin the DLL to prevent unloading
        pin_dll();

        let mut info = SampleInfo::default();
        info.mae_version = mae.get_version();

        if let Some(base) = mae.get_sample_base_info() {
            info.file_name = base.get_file_name();
            info.file_md5 = base.get_md5();
            info.file_size = base.file_size;
            info.file_type = base.get_file_type();
            info.pe_compiler = base.get_compiler();
            info.pe_linker = base.get_linker();
            info.pe_protecter = base.get_protecter();
            info.pe_time = base.get_pe_time();
        }

        if let Some(ext) = mae.get_sample_ext_info() {
            info.file_sha1 = ext.get_sha1();
            info.file_sha256 = ext.get_sha256();
        }

        // 检查 GUI 是否已经在运行
        if let Some(sender) = GUI_SENDER.get() {
            // GUI 已运行，发送新数据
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
        
        // 尝试设置全局 sender
        if GUI_SENDER.set(tx).is_err() {
            log_debug("Another thread already initialized GUI");
            return true;
        }

        std::thread::spawn(move || {
            log_debug("EguiPlugin thread started");
            let result = std::panic::catch_unwind(|| {
                gui::run_gui(info, rx);
            });
            match result {
                Ok(_) => log_debug("EguiPlugin GUI finished"),
                Err(e) => {
                    let msg = if let Some(s) = e.downcast_ref::<&str>() {
                        format!("Panic: {}", s)
                    } else if let Some(s) = e.downcast_ref::<String>() {
                        format!("Panic: {}", s)
                    } else {
                        format!("Panic: Unknown (Any) - {:?}", e)
                    };
                    log_debug(&format!("EguiPlugin GUI panicked: {}", msg));
                }
            }
        });

        true
    }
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
    path.push("mae_plugin_egui_debug.log");
    
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{}", msg);
    }
}

mae_plugin_export!(EguiPlugin, EguiPlugin::default());
