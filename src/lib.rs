mod manifest;

#[plugin_macro::plugin]
mod plugin {
    use crate::manifest::MANIFEST;
    use msla_plugin_system::{
        abi_types::error::PluginError,
        types::plugin_api::{PluginInfo, PluginLifecycle},
    };

    struct TemplatePlugin {}

    impl TemplatePlugin {
        /// Inside macro, rust calls Plugin::new() to create new plugin instance
        pub fn new() -> Self {
            Self {}
        }
    }

    #[plugin_feat(main)]
    impl PluginLifecycle for TemplatePlugin {
        fn on_load(&mut self) -> Result<(), PluginError> {
            println!("on_load()");

            Ok(())
        }

        fn on_unload(&mut self) {
            println!("on_unload()")
        }

        fn get_info(&self) -> PluginInfo {
            PluginInfo {
                ver: MANIFEST.general_info.version,
                plugin_id: MANIFEST.general_info.plugin_id.to_string(),
            }
        }
    }
}
