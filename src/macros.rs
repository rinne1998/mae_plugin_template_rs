#[macro_export]
macro_rules! mae_plugin_export {
    ($plugin_type:ty, $plugin_init:expr) => {
        use std::os::raw::{c_char, c_int};
        use std::ffi::c_void;

        // 全局插件存储
        static PLUGIN_INSTANCE: $crate::plugin::GlobalPlugin<$plugin_type> =
            $crate::plugin::GlobalPlugin::new();

        // 虚表实例
        static VTABLE: $crate::ffi::IPluginVTable = $crate::ffi::IPluginVTable {
            plugin_version: plugin_version_impl,
            plugin_name: plugin_name_impl,
            plugin_author: plugin_author_impl,
            plugin_entrypoint: plugin_entrypoint_impl,
        };

        // 全局插件对象
        static mut PLUGIN_OBJECT: $crate::ffi::IPluginObject = $crate::ffi::IPluginObject {
            vtable: std::ptr::null(),
            user_data: std::ptr::null_mut(),
        };


        #[no_mangle]
        unsafe extern "C" fn plugin_version_impl(_this: *mut c_void) -> c_int {
            if let Some(wrapper) = PLUGIN_INSTANCE.get() {
                wrapper.plugin().version()
            } else {
                0
            }
        }

        #[no_mangle]
        unsafe extern "C" fn plugin_name_impl(
            _this: *mut c_void,
            name: *mut c_char,
            size: c_int,
        ) -> c_int {
            if let Some(wrapper) = PLUGIN_INSTANCE.get() {
                $crate::ffi::string_to_cstr(wrapper.plugin().name(), name, size)
            } else {
                0
            }
        }

        #[no_mangle]
        unsafe extern "C" fn plugin_author_impl(
            _this: *mut c_void,
            name: *mut c_char,
            size: c_int,
        ) -> c_int {
            if let Some(wrapper) = PLUGIN_INSTANCE.get() {
                $crate::ffi::string_to_cstr(wrapper.plugin().author(), name, size)
            } else {
                0
            }
        }

        #[no_mangle]
        unsafe extern "C" fn plugin_entrypoint_impl(
            _this: *mut c_void,
            mae: *mut c_void,
        ) -> $crate::ffi::BOOL {
            if let Some(wrapper) = PLUGIN_INSTANCE.get() {
                if let Some(mae_ref) = $crate::ffi::IMAE::from_ptr(mae) {
                    $crate::plugin::bool_to_win_bool(wrapper.plugin().entrypoint(mae_ref))
                } else {
                    $crate::ffi::FALSE
                }
            } else {
                $crate::ffi::FALSE
            }
        }

        /// 创建插件实例
        #[no_mangle]
        pub unsafe extern "C" fn CreatePluginInstance() -> *mut $crate::ffi::IPluginObject {
            // 初始化插件
            PLUGIN_INSTANCE.init($plugin_init);

            // 设置虚表指针
            PLUGIN_OBJECT.vtable = &VTABLE;

            &mut PLUGIN_OBJECT
        }

        #[no_mangle]
        pub unsafe extern "C" fn DestroyPluginInstance(
            _plugin: *mut $crate::ffi::IPluginObject,
        ) {
            // 全局静态实例，不需要手动释放
        }
    };
}
