use std::os::raw::{c_char, c_int};

/// Windows MAX_PATH 常量
pub const MAX_PATH: usize = 260;

/// Windows BOOL 类型
pub type BOOL = c_int;
/// Windows DWORD 类型
pub type DWORD = u32;

pub const TRUE: BOOL = 1;
pub const FALSE: BOOL = 0;

/// MAE 样本基础信息结构体
/// 对应 C++版本的 MAE_Sample_BaseInfo
#[repr(C)]
#[derive(Debug, Clone)]
pub struct MAE_Sample_BaseInfo {
    /// 文件名 (如: C:\\yoda's Cryptor v1.3.exe)
    pub file_name: [c_char; MAX_PATH],
    /// 文件 MD5 (如: 2683f54f834b6d9e95c841fc7f845a45)
    pub file_md5: [c_char; 33],
    /// 文件大小 (如: 224168)
    pub file_size: DWORD,
    /// 文件类型 (如: i386)
    pub file_type: [c_char; 128],
    /// PE 编译器信息
    pub pe_compiler: [c_char; 128],
    /// PE 链接器信息
    pub pe_linker: [c_char; 128],
    /// PE 保护器信息
    pub pe_protecter: [c_char; 128],
    /// PE 时间戳
    pub pe_time: [c_char; 64],
}

impl Default for MAE_Sample_BaseInfo {
    fn default() -> Self {
        Self {
            file_name: [0; MAX_PATH],
            file_md5: [0; 33],
            file_size: 0,
            file_type: [0; 128],
            pe_compiler: [0; 128],
            pe_linker: [0; 128],
            pe_protecter: [0; 128],
            pe_time: [0; 64],
        }
    }
}

impl MAE_Sample_BaseInfo {
    /// 获取文件名字符串
    pub fn get_file_name(&self) -> String {
        cstr_to_string(&self.file_name)
    }

    /// 获取MD5字符串
    pub fn get_md5(&self) -> String {
        cstr_to_string(&self.file_md5)
    }

    /// 获取文件类型字符串
    pub fn get_file_type(&self) -> String {
        cstr_to_string(&self.file_type)
    }

    /// 获取编译器信息
    pub fn get_compiler(&self) -> String {
        cstr_to_string(&self.pe_compiler)
    }

    /// 获取链接器信息
    pub fn get_linker(&self) -> String {
        cstr_to_string(&self.pe_linker)
    }

    /// 获取保护器信息
    pub fn get_protecter(&self) -> String {
        cstr_to_string(&self.pe_protecter)
    }

    /// 获取PE时间
    pub fn get_pe_time(&self) -> String {
        cstr_to_string(&self.pe_time)
    }
}

/// MAE 样本扩展信息结构体
/// 对应 C++版本的 MAE_Sample_ExtInfo
#[repr(C)]
#[derive(Debug, Clone)]
pub struct MAE_Sample_ExtInfo {
    /// 文件 SHA1
    pub file_sha1: [c_char; 41],
    /// 文件 SHA256
    pub file_sha256: [c_char; 65],
}

impl Default for MAE_Sample_ExtInfo {
    fn default() -> Self {
        Self {
            file_sha1: [0; 41],
            file_sha256: [0; 65],
        }
    }
}

impl MAE_Sample_ExtInfo {
    /// 获取SHA1字符串
    pub fn get_sha1(&self) -> String {
        cstr_to_string(&self.file_sha1)
    }

    /// 获取SHA256字符串
    pub fn get_sha256(&self) -> String {
        cstr_to_string(&self.file_sha256)
    }
}

/// IMAE 虚表
#[repr(C)]
pub struct IMAEVTable {
    /// 获取MAE版本
    pub get_version: unsafe extern "C" fn(this: *mut std::ffi::c_void) -> c_int,

    /// 获取样本基础信息
    pub get_sample_base_info:
        unsafe extern "C" fn(this: *mut std::ffi::c_void, info: *mut MAE_Sample_BaseInfo) -> BOOL,

    /// 获取样本扩展信息
    #[cfg(not(all(windows, target_arch = "x86")))]
    pub get_sample_ext_info:
        unsafe extern "C" fn(this: *mut std::ffi::c_void, info: *mut MAE_Sample_ExtInfo) -> BOOL,
}

/// IMAE 对象
#[repr(C)]
pub struct IMAE {
    /// 虚表指针
    pub vtable: *const IMAEVTable,
}

impl IMAE {
    /// 从原始指针创建IMAE引用
    ///
    /// 调用者必须确保指针有效且指向有效的IMAE对象
    pub unsafe fn from_ptr<'a>(ptr: *mut std::ffi::c_void) -> Option<&'a Self> {
        if ptr.is_null() {
            None
        } else {
            Some(&*(ptr as *const IMAE))
        }
    }

    /// 获取MAE版本
    pub fn get_version(&self) -> i32 {
        unsafe {
            let vtable = &*self.vtable;
            (vtable.get_version)(self as *const _ as *mut std::ffi::c_void)
        }
    }

    /// 获取样本基础信息
    pub fn get_sample_base_info(&self) -> Option<MAE_Sample_BaseInfo> {
        let mut info = MAE_Sample_BaseInfo::default();
        unsafe {
            let vtable = &*self.vtable;
            if (vtable.get_sample_base_info)(self as *const _ as *mut std::ffi::c_void, &mut info)
                != FALSE
            {
                Some(info)
            } else {
                None
            }
        }
    }

    /// 获取样本扩展信息
    pub fn get_sample_ext_info(&self) -> Option<MAE_Sample_ExtInfo> {
        let mut info = MAE_Sample_ExtInfo::default();
        unsafe {
            let vtable = &*self.vtable;
            if (vtable.get_sample_ext_info)(self as *const _ as *mut std::ffi::c_void, &mut info)
                != FALSE
            {
                Some(info)
            } else {
                None
            }
        }
    }
}

/// IPlugin 虚表结构
#[repr(C)]
pub struct IPluginVTable {
    pub plugin_version: unsafe extern "C" fn(this: *mut std::ffi::c_void) -> c_int,

    pub plugin_name:
        unsafe extern "C" fn(this: *mut std::ffi::c_void, name: *mut c_char, size: c_int) -> c_int,

    pub plugin_author:
        unsafe extern "C" fn(this: *mut std::ffi::c_void, name: *mut c_char, size: c_int) -> c_int,

    pub plugin_entrypoint:
        unsafe extern "C" fn(this: *mut std::ffi::c_void, mae: *mut std::ffi::c_void) -> BOOL,
}

/// IPlugin 对象
#[repr(C)]
pub struct IPluginObject {
    pub vtable: *const IPluginVTable,
    pub user_data: *mut std::ffi::c_void,
}

/// 将 C 字符串数组转换为 Rust String
pub fn cstr_to_string(arr: &[c_char]) -> String {
    let bytes: Vec<u8> = arr
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 将 Rust 字符串复制到 C 字符串缓冲区
/// 返回复制的字节数（包括null终止符）
pub fn string_to_cstr(s: &str, buf: *mut c_char, buf_size: c_int) -> c_int {
    if buf.is_null() || buf_size <= 0 {
        return 0;
    }

    let bytes = s.as_bytes();
    let copy_len = std::cmp::min(bytes.len(), (buf_size - 1) as usize);

    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf as *mut u8, copy_len);
        *buf.add(copy_len) = 0; // null 终止符
    }

    (copy_len + 1) as c_int
}
