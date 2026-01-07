//! GUI 模块 - ThreatBook 文件信誉查询界面

use eframe::egui;
use std::sync::mpsc::Receiver;
use crate::SampleInfo;
use crate::api::{self, ApiConfig, FileReportResponse};

/// 查询状态
#[derive(Clone, Default)]
enum QueryState {
    #[default]
    Idle,
    Loading,
    Success(FileReportResponse),
    Error(String),
}

/// ThreatBook 查询应用
struct ThreatBookApp {
    info: SampleInfo,
    receiver: Receiver<SampleInfo>,
    api_key: String,
    api_key_visible: bool,
    query_state: QueryState,
    selected_hash: HashType,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum HashType {
    MD5,
    SHA1,
    #[default]
    SHA256,
}

impl ThreatBookApp {
    fn new(info: SampleInfo, receiver: Receiver<SampleInfo>) -> Self {
        // 加载保存的 API Key
        let config = ApiConfig::load(&info.plugin_dir);
        
        Self {
            api_key: config.api_key,
            api_key_visible: false,
            query_state: QueryState::Idle,
            selected_hash: HashType::SHA256,
            info,
            receiver,
        }
    }

    fn get_selected_hash(&self) -> &str {
        match self.selected_hash {
            HashType::MD5 => &self.info.file_md5,
            HashType::SHA1 => &self.info.file_sha1,
            HashType::SHA256 => &self.info.file_sha256,
        }
    }

    fn save_api_key(&self) {
        let config = ApiConfig {
            api_key: self.api_key.clone(),
        };
        if let Err(e) = config.save(&self.info.plugin_dir) {
            log_debug(&format!("保存 API Key 失败: {}", e));
        } else {
            log_debug("API Key 已保存");
        }
    }

    fn do_query(&mut self) {
        if self.api_key.is_empty() {
            self.query_state = QueryState::Error("请先填写 API Key".to_string());
            return;
        }

        let hash = self.get_selected_hash().to_string();
        if hash.is_empty() {
            self.query_state = QueryState::Error("文件哈希为空".to_string());
            return;
        }

        self.query_state = QueryState::Loading;
        
        match api::query_file_report(&self.api_key, &hash) {
            Ok(response) => {
                if response.response_code == 0 {
                    self.query_state = QueryState::Success(response);
                } else {
                    self.query_state = QueryState::Error(format!(
                        "API 错误: {} (code: {})",
                        response.verbose_msg, response.response_code
                    ));
                }
            }
            Err(e) => {
                self.query_state = QueryState::Error(e);
            }
        }
    }
}

impl eframe::App for ThreatBookApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 拦截关闭请求
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            log_debug("Close requested - minimizing instead");
        }

        // 检查是否有新数据
        if let Ok(new_info) = self.receiver.try_recv() {
            self.info = new_info;
            self.query_state = QueryState::Idle;
            log_debug("GUI received new sample info");
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }

        // 设置亮色主题
        ctx.set_visuals(egui::Visuals::light());

        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("微步在线文件信誉查询");
                });

                ui.add_space(10.0);

                // API Key 设置区域
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label("API Key:");
                        if self.api_key_visible {
                            ui.add(egui::TextEdit::singleline(&mut self.api_key)
                                .desired_width(300.0)
                                .hint_text("请输入微步在线 API Key"));
                        } else {
                            let masked = "•".repeat(self.api_key.len().min(32));
                            ui.add(egui::TextEdit::singleline(&mut masked.clone())
                                .desired_width(300.0)
                                .interactive(false));
                        }
                        if ui.button(if self.api_key_visible { "🙈" } else { "👁" }).clicked() {
                            self.api_key_visible = !self.api_key_visible;
                        }
                        if ui.button("保存").clicked() {
                            self.save_api_key();
                        }
                    });
                    
                    // 编辑模式
                    if self.api_key_visible {
                        ui.horizontal(|ui| {
                            ui.label("编辑 Key:");
                            ui.add(egui::TextEdit::singleline(&mut self.api_key)
                                .desired_width(400.0)
                                .hint_text("请输入微步在线 API Key"));
                        });
                    }
                });

                ui.add_space(10.0);

                // 样本信息区域
                ui.group(|ui| {
                    ui.label(egui::RichText::new("样本信息").strong());
                    ui.separator();
                    
                    egui::Grid::new("sample_info_grid")
                        .num_columns(2)
                        .spacing([20.0, 6.0])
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
                            ui.label(&self.info.file_md5);
                            ui.end_row();

                            ui.label("SHA1:");
                            ui.label(&self.info.file_sha1);
                            ui.end_row();

                            ui.label("SHA256:");
                            ui.add(egui::Label::new(&self.info.file_sha256).wrap());
                            ui.end_row();
                        });
                });

                ui.add_space(10.0);

                // 查询控制区域
                ui.horizontal(|ui| {
                    ui.label("查询哈希:");
                    ui.radio_value(&mut self.selected_hash, HashType::MD5, "MD5");
                    ui.radio_value(&mut self.selected_hash, HashType::SHA1, "SHA1");
                    ui.radio_value(&mut self.selected_hash, HashType::SHA256, "SHA256");
                    
                    ui.add_space(20.0);
                    
                    let is_loading = matches!(self.query_state, QueryState::Loading);
                    if ui.add_enabled(!is_loading, egui::Button::new("查询文件信誉")).clicked() {
                        self.do_query();
                    }
                });

                ui.add_space(10.0);

                // 查询结果区域
                match &self.query_state {
                    QueryState::Idle => {
                        ui.label("点击「查询文件信誉」按钮开始查询");
                    }
                    QueryState::Loading => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("正在查询...");
                        });
                    }
                    QueryState::Error(msg) => {
                        ui.colored_label(egui::Color32::RED, format!("❌ {}", msg));
                    }
                    QueryState::Success(response) => {
                        self.render_report(ui, response);
                    }
                }

                ui.add_space(20.0);

                // 最小化按钮
                ui.vertical_centered(|ui| {
                    if ui.button("最小化").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });
        });
    }
}

impl ThreatBookApp {
    fn render_report(&self, ui: &mut egui::Ui, response: &FileReportResponse) {
        if let Some(data) = &response.data {
            // 概要信息
            if let Some(summary) = &data.summary {
                ui.group(|ui| {
                    ui.label(egui::RichText::new("概要").strong());
                    ui.separator();

                    egui::Grid::new("summary_grid")
                        .num_columns(2)
                        .spacing([20.0, 6.0])
                        .show(ui, |ui| {
                            ui.label("威胁等级:");
                            let level_text = api::threat_level_to_chinese(&summary.threat_level);
                            let level_color = api::threat_level_color(&summary.threat_level);
                            ui.label(egui::RichText::new(level_text).color(level_color).strong());
                            ui.end_row();

                            ui.label("威胁评分:");
                            ui.label(format!("{}/100", summary.threat_score));
                            ui.end_row();

                            if !summary.malware_type.is_empty() {
                                ui.label("病毒类型:");
                                ui.label(&summary.malware_type);
                                ui.end_row();
                            }

                            if !summary.malware_family.is_empty() {
                                ui.label("病毒家族:");
                                ui.label(&summary.malware_family);
                                ui.end_row();
                            }

                            if !summary.multi_engines.is_empty() {
                                ui.label("引擎检出:");
                                ui.label(&summary.multi_engines);
                                ui.end_row();
                            }

                            ui.label("白名单:");
                            ui.label(if summary.is_whitelist { "是" } else { "否" });
                            ui.end_row();

                            if !summary.submit_time.is_empty() {
                                ui.label("首次提交:");
                                ui.label(&summary.submit_time);
                                ui.end_row();
                            }

                            if !summary.last_detection_time.is_empty() {
                                ui.label("最后检测:");
                                ui.label(&summary.last_detection_time);
                                ui.end_row();
                            }

                            if !summary.scenes.is_empty() {
                                ui.label("场景标签:");
                                ui.label(summary.scenes.join(", "));
                                ui.end_row();
                            }
                        });
                });

                ui.add_space(10.0);
            }

            // 多引擎扫描结果
            if let Some(engines) = &data.multiengines {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("反病毒引擎检测结果").strong());
                        if !engines.detect_rate.is_empty() {
                            ui.label(format!("({})", engines.detect_rate));
                        }
                    });
                    ui.separator();

                    if !engines.scan_time.is_empty() {
                        ui.label(format!("扫描时间: {}", engines.scan_time));
                    }

                    ui.add_space(5.0);

                    let mut engines_vec: Vec<_> = engines.result.iter().collect();
                    engines_vec.sort_by(|a, b| a.0.cmp(b.0));

                    egui::Grid::new("engines_grid")
                        .num_columns(6)
                        .spacing([15.0, 4.0])
                        .striped(true)
                        .show(ui, |ui| {
                            for (i, (engine, result)) in engines_vec.iter().enumerate() {
                                let (text, color) = if *result == "safe" {
                                    ("安全".to_string(), egui::Color32::from_rgb(50, 150, 50))
                                } else {
                                    (result.to_string(), egui::Color32::from_rgb(200, 50, 50))
                                };
                                
                                ui.label(*engine);
                                ui.colored_label(color, text);

                                if (i + 1) % 3 == 0 {
                                    ui.end_row();
                                }
                            }
                        });
                });
            }
        } else {
            ui.label("未找到该文件的信誉报告");
        }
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
            .with_inner_size([800.0, 700.0])
            .with_title("微步在线文件信誉查询"),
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
        "ThreatBook File Report",
        options,
        Box::new(move |cc| {
            setup_chinese_fonts(&cc.egui_ctx);
            Ok(Box::new(ThreatBookApp::new(info, receiver)))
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
    path.push("mae_plugin_threatbook_debug.log");
    
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "[GUI] {}", msg);
    }
}

/// 配置中文字体
fn setup_chinese_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    
    #[cfg(windows)]
    {
        let font_paths = [
            "C:\\Windows\\Fonts\\msyh.ttc",
            "C:\\Windows\\Fonts\\simsun.ttc",
            "C:\\Windows\\Fonts\\simhei.ttf",
        ];
        
        for font_path in &font_paths {
            if let Ok(font_data) = std::fs::read(font_path) {
                fonts.font_data.insert(
                    "chinese_font".to_owned(),
                    egui::FontData::from_owned(font_data).into(),
                );
                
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
