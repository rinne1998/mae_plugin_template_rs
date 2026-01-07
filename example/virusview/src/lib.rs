use mae_plugin::{mae_plugin_export, MaePlugin, IMAE};

/// VirusView 查询插件
#[derive(Default)]
pub struct VirusViewPlugin;

impl MaePlugin for VirusViewPlugin {
    fn version(&self) -> i32 {
        2
    }

    fn name(&self) -> &str {
        "QueryVirusView_rs"
    }

    fn author(&self) -> &str {
        "Mike@antiy.com"
    }

    fn entrypoint(&self, mae: &IMAE) -> bool {
        // 获取样本基础信息
        if let Some(info) = mae.get_sample_base_info() {
            let md5 = info.get_md5();

            if md5.is_empty() {
                eprintln!("当前样本MD5无效！");
                return true;
            }

            // 构建URL
            // 这里有Bug，病毒百科不支持根据Hash查询信息
            let url = format!("https://www.virusview.net/queryResultList?name={}", md5);

            // 打开浏览器
            {
                use windows::core::PCWSTR;
                use windows::Win32::UI::Shell::ShellExecuteW;
                use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

                let url_wide: Vec<u16> = url.encode_utf16().chain(std::iter::once(0)).collect();
                let open: Vec<u16> = "open".encode_utf16().chain(std::iter::once(0)).collect();

                unsafe {
                    ShellExecuteW(
                        None,
                        PCWSTR(open.as_ptr()),
                        PCWSTR(url_wide.as_ptr()),
                        None,
                        None,
                        SW_SHOWNORMAL,
                    );
                }
            }
        }

        true
    }
}

// 导出插件
mae_plugin_export!(VirusViewPlugin, VirusViewPlugin::default());
