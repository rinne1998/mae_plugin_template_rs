//! ThreatBook API 模块

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// API 配置
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct ApiConfig {
    pub api_key: String,
}

impl ApiConfig {
    /// 从文件加载配置
    pub fn load(plugin_dir: &str) -> Self {
        let config_path = format!("{}\\threatbook_config.json", plugin_dir);
        if let Ok(content) = std::fs::read_to_string(&config_path) {
            if let Ok(config) = serde_json::from_str(&content) {
                return config;
            }
        }
        Self::default()
    }

    /// 保存配置到文件
    pub fn save(&self, plugin_dir: &str) -> Result<(), String> {
        let config_path = format!("{}\\threatbook_config.json", plugin_dir);
        let content = serde_json::to_string_pretty(self)
            .map_err(|e| format!("序列化失败: {}", e))?;
        std::fs::write(&config_path, content)
            .map_err(|e| format!("写入文件失败: {}", e))?;
        Ok(())
    }
}

/// 文件信誉报告响应
#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileReportResponse {
    pub response_code: i32,
    pub verbose_msg: String,
    #[serde(default)]
    pub data: Option<FileReportData>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileReportData {
    #[serde(default)]
    pub summary: Option<FileSummary>,
    #[serde(default)]
    pub multiengines: Option<MultiEnginesResult>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct FileSummary {
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub md5: String,
    #[serde(default)]
    pub file_name: String,
    #[serde(default)]
    pub file_type: String,
    #[serde(default)]
    pub file_size: u64,
    #[serde(default)]
    pub threat_level: String,
    #[serde(default)]
    pub threat_score: i32,
    #[serde(default)]
    pub malware_type: String,
    #[serde(default)]
    pub malware_family: String,
    #[serde(default)]
    pub is_whitelist: bool,
    #[serde(default)]
    pub submit_time: String,
    #[serde(default)]
    pub last_detection_time: String,
    #[serde(default)]
    pub multi_engines: String,
    #[serde(default)]
    pub scenes: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MultiEnginesResult {
    #[serde(default)]
    pub result: HashMap<String, String>,
    #[serde(default)]
    pub scan_time: String,
    #[serde(default)]
    pub detect_rate: String,
}

/// 查询文件信誉报告
pub fn query_file_report(api_key: &str, file_hash: &str) -> Result<FileReportResponse, String> {
    let url = format!(
        "https://api.threatbook.cn/v3/file/report?apikey={}&resource={}&query_fields=summary,multiengines",
        api_key, file_hash
    );

    let response = ureq::get(&url)
        .call()
        .map_err(|e| format!("请求失败: {}", e))?;

    let body = response
        .into_string()
        .map_err(|e| format!("读取响应失败: {}", e))?;

    serde_json::from_str(&body)
        .map_err(|e| format!("解析响应失败: {}", e))
}

/// 威胁等级转中文
pub fn threat_level_to_chinese(level: &str) -> &'static str {
    match level {
        "malicious" => "恶意",
        "suspicious" => "可疑",
        "clean" => "安全",
        "unknown" => "未知",
        _ => "未知",
    }
}

/// 威胁等级对应的颜色
pub fn threat_level_color(level: &str) -> egui::Color32 {
    match level {
        "malicious" => egui::Color32::from_rgb(220, 50, 50),
        "suspicious" => egui::Color32::from_rgb(230, 150, 50),
        "clean" => egui::Color32::from_rgb(50, 180, 50),
        _ => egui::Color32::GRAY,
    }
}

use eframe::egui;
