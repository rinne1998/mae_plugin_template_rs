//! GUI 模块 - 使用 egui 创建样本信息查看器

use eframe::egui;
use std::sync::mpsc::Receiver;
use crate::SampleInfo;

/// 样本信息查看
struct SampleInfoApp {
    info: SampleInfo,
    receiver: Receiver<SampleInfo>,
    #[allow(unused)]
    close_requested: bool,
}

impl SampleInfoApp {
    fn new(info: SampleInfo, receiver: Receiver<SampleInfo>) -> Self {
        Self { info, receiver, close_requested: false }
    }
}

impl eframe::App for SampleInfoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 拦截关闭请求 - 最小化而不是关闭
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            log_debug("Close requested - minimizing instead");
        }

        // 检查是否有新数据
        if let Ok(new_info) = self.receiver.try_recv() {
            self.info = new_info;
            log_debug("GUI received new sample info");
            // 恢复窗口（如果最小化）
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        // 设置白色/亮色主题
        ctx.set_visuals(egui::Visuals::light());

        egui::CentralPanel::default().show(ctx, |ui| {
            // 使用滚动区域以防内容过多
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("MAE 样本信息查看");
                });

                ui.add_space(10.0);
                
                // MAE 版本
                ui.horizontal(|ui| {
                    ui.label("MAE 版本:");
                    ui.label(format!("v{}", self.info.mae_version));
                });

                ui.separator();

                // 基础信息区域
                ui.collapsing("基础信息", |ui| {
                    egui::Grid::new("base_info_grid")
                        .num_columns(2)
                        .spacing([20.0, 8.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label("文件名:");
                            ui.label(&self.info.file_name);
                            ui.end_row();

                            ui.label("文件大小:");
                            ui.label(format_size(self.info.file_size));
                            ui.end_row();

                            ui.label("文件类型:");
                            ui.label(&self.info.file_type);
                            ui.end_row();

                            ui.label("MD5:");
                            ui.add(egui::Label::new(&self.info.file_md5).wrap());
                            ui.end_row();

                            ui.label("编译器:");
                            ui.label(&self.info.pe_compiler);
                            ui.end_row();

                            ui.label("链接器:");
                            ui.label(&self.info.pe_linker);
                            ui.end_row();

                            ui.label("保护器:");
                            ui.label(&self.info.pe_protecter);
                            ui.end_row();

                            ui.label("PE时间戳:");
                            ui.label(&self.info.pe_time);
                            ui.end_row();
                        });
                });

                ui.add_space(5.0);

                // 哈希信息区域
                ui.collapsing("哈希信息", |ui| {
                    egui::Grid::new("hash_info_grid")
                        .num_columns(2)
                        .spacing([20.0, 8.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.label("SHA1:");
                            ui.add(egui::Label::new(&self.info.file_sha1).wrap());
                            ui.end_row();

                            ui.label("SHA256:");
                            ui.add(egui::Label::new(&self.info.file_sha256).wrap());
                            ui.end_row();
                        });
                });

                ui.add_space(20.0);

                // 最小化按钮（而不是关闭，因为 EventLoop 无法重新创建）
                ui.vertical_centered(|ui| {
                    if ui.button("最小化").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });
        });
    }
}

/// 格式化文件大小
fn format_size(size: u32) -> String {
    if size < 1024 {
        format!("{} B", size)
    } else if size < 1024 * 1024 {
        format!("{:.2} KB", size as f64 / 1024.0)
    } else {
        format!("{:.2} MB", size as f64 / 1024.0 / 1024.0)
    }
}

/// 运行 GUI
pub fn run_gui(info: SampleInfo, receiver: Receiver<SampleInfo>) {
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 600.0])
            .with_title("MAE 样本信息查看"),
        ..Default::default()
    };

    #[cfg(windows)]
    {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        options.event_loop_builder = Some(Box::new(|builder| {
            builder.with_any_thread(true);
        }));
    }

    log_debug("Starting eframe::run_native");
    let res = eframe::run_native(
        "MAE Sample Info Viewer",
        options,
        Box::new(move |cc| {
            // 配置中文字体
            setup_chinese_fonts(&cc.egui_ctx);
            Ok(Box::new(SampleInfoApp::new(info, receiver)))
        }),
    );
    
    if let Err(e) = res {
        log_debug(&format!("eframe::run_native failed: {}", e));
    } else {
        log_debug("eframe::run_native finished successfully");
    }
}

fn log_debug(msg: &str) {
    use std::fs::OpenOptions;
    use std::io::Write;
    
    let mut path = std::env::temp_dir();
    path.push("mae_plugin_egui_debug.log");
    
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[GUI] {}", msg);
    }
}

/// 配置中文字体
fn setup_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    
    // 尝试加载 Windows 系统中文字体
    #[cfg(windows)]
    {
        // 尝试加载微软雅黑
        let font_paths = [
            "C:\\Windows\\Fonts\\msyh.ttc",      // 微软雅黑
            "C:\\Windows\\Fonts\\simsun.ttc",    // 宋体
            "C:\\Windows\\Fonts\\simhei.ttf",    // 黑体
        ];
        
        for font_path in &font_paths {
            if let Ok(font_data) = std::fs::read(font_path) {
                fonts.font_data.insert(
                    "chinese_font".to_owned(),
                    egui::FontData::from_owned(font_data).into(),
                );
                
                // 将中文字体添加到所有字体族的首位
                fonts.families
                    .entry(egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "chinese_font".to_owned());
                fonts.families
                    .entry(egui::FontFamily::Monospace)
                    .or_default()
                    .insert(0, "chinese_font".to_owned());
                
                log_debug(&format!("Loaded Chinese font: {}", font_path));
                break;
            }
        }
    }
    
    ctx.set_fonts(fonts);
}
