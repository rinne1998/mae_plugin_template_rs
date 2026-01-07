use crate::ffi::{IMAE, BOOL, TRUE, FALSE};

pub trait MaePlugin: Send + Sync {
    /// 返回插件版本号
    fn version(&self) -> i32;

    /// 返回插件名称
    fn name(&self) -> &str;

    /// 返回插件作者
    fn author(&self) -> &str;

    /// 插件入口点 - 当用户在MAE中触发插件时调用
    /// 
    /// # 参数
    /// * `mae` - MAE 接口，可以用来获取当前样本信息
    /// 
    /// # 返回
    /// * `true` - 执行成功
    /// * `false` - 执行失败
    fn entrypoint(&self, mae: &IMAE) -> bool;
}

pub struct PluginWrapper<P: MaePlugin> {
    plugin: P,
}

impl<P: MaePlugin> PluginWrapper<P> {
    pub fn new(plugin: P) -> Self {
        Self { plugin }
    }

    pub fn plugin(&self) -> &P {
        &self.plugin
    }
}

pub struct GlobalPlugin<P: MaePlugin + 'static> {
    instance: std::sync::OnceLock<PluginWrapper<P>>,
}

impl<P: MaePlugin + 'static> GlobalPlugin<P> {
    pub const fn new() -> Self {
        Self {
            instance: std::sync::OnceLock::new(),
        }
    }

    pub fn init(&self, plugin: P) -> &PluginWrapper<P> {
        self.instance.get_or_init(|| PluginWrapper::new(plugin))
    }

    pub fn get(&self) -> Option<&PluginWrapper<P>> {
        self.instance.get()
    }
}

#[inline]
pub fn bool_to_win_bool(b: bool) -> BOOL {
    if b { TRUE } else { FALSE }
}
