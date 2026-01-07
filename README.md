# MAE Plugin Template for Rust

使用 Rust 为 MAE 开发插件的 **非官方模板**。

[MAE](https://bbs.antiy.cn/forum.php?mod=forumdisplay&fid=128)（Malware Analysis Environment）是安天安全研究与应急响应中心（安天CERT）自研自用的分析工具环境。

本仓库提供：

- **基础封装**：对 C++ 插件接口的 FFI 封装与抽象。
- **统一 Trait**：`MaePlugin` 插件接口定义与导出宏。
- **示例工程**：包括 GUI 示例、VirusView 示例、微步情报查询示例等，方便快速上手。

---

## 目录

- **[项目结构](#项目结构)**
- **[环境要求](#环境要求)**
- **[快速开始](#快速开始)**
- **[API 概览](#api-概览)**
- **[示例说明](#示例说明)**

---

## 项目结构

仓库顶层结构：

```text
mae_plugin_template_rs/
├── Cargo.toml              # 项目配置
├── README.md               # 说明文档
├── src/
│   ├── lib.rs              # 对外导出入口
│   ├── ffi.rs              # 与 C++ 的 FFI 类型与接口定义
│   ├── plugin.rs           # MaePlugin trait 定义
│   └── macros.rs           # 导出插件的宏定义（mae_plugin_export!）
├── example/
│   ├── gui/                # GUI 示例插件（基于egui）
│   ├── virusview/          # VirusView 集成示例
│   └── query_threatbook/   # 调用 ThreatBook API 的示例插件
└── target/                 # 编译输出（由 Cargo 生成）
```
---

## 环境要求

- **Rust 工具链**：MSRV 1.86.0
- **操作系统**：
  - 构建/开发：Windows / macOS ；
  - 运行环境：MAE 为 **Windows 程序**，当前主要目标为 **64 位 Windows（x86_64）**。
- **交叉编译（可选）**：
  - 使用 [`cargo-xwin`](https://github.com/rust-cross/cargo-xwin) 在 macOS 上交叉编译target `x86_64-pc-windows-msvc`。

---

## 快速开始

### 1. 创建新插件工程

```bash
cargo new my_plugin --lib
cd my_plugin
```

### 2. 添加依赖

在你的插件 `Cargo.toml` 中配置（示例）：

```toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]     # 生成可被 MAE 加载的 DLL

[dependencies]
mae_plugin = { path = "../mae_plugin_template_rs" }

[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = ["Win32_UI_Shell"] }
```


### 3. 实现插件逻辑

基本骨架如下（仅示意，实际 API 以模板中的定义为准）：

```rust
use mae_plugin::{MaePlugin, IMAE, mae_plugin_export};

#[derive(Default)]
struct MyPlugin;

impl MaePlugin for MyPlugin {
    fn version(&self) -> i32 { 1 }

    fn name(&self) -> &str { "我的插件" }

    fn author(&self) -> &str { "作者名" }

    fn entrypoint(&self, mae: &IMAE) -> bool {
        // 访问样本基础信息
        if let Some(info) = mae.get_sample_base_info() {
            println!("文件: {}", info.get_file_name());
            println!("MD5: {}", info.get_md5());
            println!("大小: {} bytes", info.file_size);
        }

        // 访问样本扩展信息
        if let Some(ext) = mae.get_sample_ext_info() {
            println!("SHA1: {}", ext.get_sha1());
            println!("SHA256: {}", ext.get_sha256());
        }

        true
    }
}

// 导出插件入口（为 MAE 提供 Create/Destroy 等导出符号）
mae_plugin_export!(MyPlugin, MyPlugin::default());
```

### 4. 本地构建

**64 位 Windows：**

```bash
# 在 Windows 上
cargo build --release --target x86_64-pc-windows-msvc

# 在 macOS/Linux 上使用 cargo-xwin 交叉编译
cargo xwin build --release --target x86_64-pc-windows-msvc
```

生成的 DLL 默认位于：

```text
target/<target-triple>/release/my_plugin.dll
```

**重要提示**：仅在64位Windows上测试通过，MAE官方推荐x64。

---

### 部署到 MAE

- 将 `my_plugin.dll` 拷贝到 MAE 的 `modules` 目录
- 重新启动 MAE

---

## API 概览
### MaePlugin Trait

```rust
pub trait MaePlugin: Send + Sync {
    /// 返回插件版本号
    fn version(&self) -> i32;

    /// 返回插件名称
    fn name(&self) -> &str;

    /// 返回插件作者
    fn author(&self) -> &str;

    /// 插件入口点
    fn entrypoint(&self, mae: &IMAE) -> bool;
}
```

### IMAE 接口

`IMAE` 是 MAE 引擎暴露给插件的核心接口，用于访问样本信息、环境信息等：

```rust
impl IMAE {
    /// 获取 MAE 版本
    pub fn get_version(&self) -> i32;

    /// 获取样本基础信息
    pub fn get_sample_base_info(&self) -> Option<MAE_Sample_BaseInfo>;

    /// 获取样本扩展信息
    pub fn get_sample_ext_info(&self) -> Option<MAE_Sample_ExtInfo>;
}
```

### MAE_Sample_BaseInfo

样本基础信息结构体常用字段：

| 字段           | 说明       | 辅助方法          |
|----------------|------------|-------------------|
| `file_name`    | 文件路径   | `get_file_name()` |
| `file_md5`     | MD5 哈希   | `get_md5()`       |
| `file_size`    | 文件大小   | -                 |
| `file_type`    | 文件类型   | `get_file_type()` |
| `pe_compiler`  | 编译器信息 | `get_compiler()`  |
| `pe_linker`    | 链接器信息 | `get_linker()`    |
| `pe_protecter` | 保护器信息 | `get_protecter()` |
| `pe_time`      | PE 时间戳  | `get_pe_time()`   |

### MAE_Sample_ExtInfo

样本扩展信息结构体常用字段：

| 字段          | 说明       | 辅助方法   |
|---------------|------------|------------|
| `file_sha1`   | SHA1 哈希  | `get_sha1()`   |
| `file_sha256` | SHA256 哈希| `get_sha256()` |

---

## 示例说明

本仓库提供了三个示例工程，位于 `example/` 目录：

- **`example/gui/`**
  - 开发带有 GUI 交互的 MAE 插件；

- **`example/virusview/`**
  - 官方C++模板中的示例插件，用系统浏览器打开计算机病毒百科；

- **`example/query_threatbook/`**
  - 调用微步威胁情报 API 的示例插件；
  - 使用前需要在GUI中填写你自己的微步 API Key（切勿硬编码在公开仓库）。

