pub mod ffi;
pub mod macros;
pub mod plugin;


pub use ffi::{
    IMAE, 
    MAE_Sample_BaseInfo, 
    MAE_Sample_ExtInfo,
    BOOL, TRUE, FALSE,
    MAX_PATH, DWORD,
    IPluginObject, IPluginVTable,
    cstr_to_string, string_to_cstr,
};
pub use plugin::{MaePlugin, PluginWrapper, GlobalPlugin, bool_to_win_bool};
