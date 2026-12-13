use anyhow::{Context as _, Result, bail, ensure};
use embedded_gpui::{PluginHost, PluginHostHandle as _, PluginOptions, Remote, Surface, shared};
use embedded_gpui_js::{JsRuntimeApi, JsRuntimeApiCaller as _};
use gpui::{App, AppContext, Context, Entity, EventEmitter, PlatformTextSystem, Task};
use protocol::{Description, Host, Plate, PlatePlugin, PlatePluginCaller as _};
use std::{path::Path, sync::Arc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    JavaScript,
}

impl Language {
    pub fn name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::JavaScript => "JavaScript",
        }
    }

    pub fn load(self, text: Arc<dyn PlatformTextSystem>, cx: &mut App) -> Task<Result<Guest>> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let file = match self {
            Self::Rust => "plate.wasm",
            Self::JavaScript => "js_runtime.wasm",
        };
        let path = root.join("target/wasm32-wasip2/plugin").join(file);
        let loading = PluginHost::load(path, PluginOptions::new(text), cx);
        cx.spawn(async move |cx| {
            let host = loading.await.context("Could not start the component")?;
            if self == Self::JavaScript {
                // Supply the source explicitly so syntax errors reach the UI and
                // the guest needs no access to the project directory.
                let script = std::fs::read_to_string(root.join("plugins/inspector/index.js"))
                    .context("Cannot read the inspector script")?;
                let error = cx
                    .update(|cx| host.root::<JsRuntimeApi>(cx).load(script, cx))
                    .await?;
                if let Some(message) = error {
                    bail!("{message}");
                }
            }

            let (api, input, surface) = cx.update(|cx| {
                let input = cx.new(|_| Input);
                host.share_root(&input, cx);
                (host.root::<PlatePlugin>(cx), input, cx.new(Surface::new))
            });
            let info = cx
                .update(|cx| api.describe(cx))
                .await
                .context("Reading plugin description")?;
            ensure!(info.api == 1, "Unsupported plugin API {}", info.api);
            Ok(Guest {
                host,
                api,
                input,
                surface,
                info,
            })
        })
    }
}

pub struct Input;
impl EventEmitter<String> for Input {}

#[shared]
impl Host for Input {
    fn invoke(&mut self, operation: String, cx: &mut Context<Self>) {
        cx.emit(operation);
    }
}

pub struct Guest {
    host: Entity<PluginHost>,
    pub api: Remote<PlatePlugin>,
    pub input: Entity<Input>,
    pub surface: Entity<Surface>,
    pub info: Description,
}

impl Guest {
    pub fn mount(&self, plate: Plate, cx: &mut App) -> Task<Result<()>> {
        let surface = self.host.share(&self.surface, cx);
        let request = self.api.mount(surface, plate, cx);
        cx.spawn(async move |_| {
            if let Some(error) = request.await? {
                bail!("{error}");
            }
            Ok(())
        })
    }
}
