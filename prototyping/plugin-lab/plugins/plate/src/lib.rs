#![cfg(target_arch = "wasm32")]

mod drawing;

use drawing::Drawing;
use embedded_gpui::{
    Plugin, Ref, open_view, register_plugin, share_root, shared, surface::SurfaceApi,
};
use gpui::{App, AppContext, Context, Entity};
use protocol::{Description, Plate, PlatePlugin};

struct PlateExtension {
    _backend: Entity<Backend>,
}

impl Plugin for PlateExtension {
    fn new(cx: &mut App) -> Self {
        let backend = cx.new(|_| Backend { view: None });
        share_root(&backend, cx);
        Self { _backend: backend }
    }
}

register_plugin!(PlateExtension);

struct Backend {
    view: Option<Entity<Drawing>>,
}

#[shared]
impl PlatePlugin for Backend {
    fn describe(&mut self, _cx: &mut Context<Self>) -> Description {
        Description {
            api: 1,
            title: "Drawing".into(),
            operations: ["rotate", "toggle_bore", "toggle_mounts"]
                .map(String::from)
                .into(),
        }
    }

    fn edit(
        &mut self,
        mut plate: Plate,
        operation: String,
        _cx: &mut Context<Self>,
    ) -> Option<Plate> {
        match operation.as_str() {
            "rotate" => std::mem::swap(&mut plate.width, &mut plate.depth),
            "toggle_bore" => plate.bore = !plate.bore,
            "toggle_mounts" => plate.mounts = !plate.mounts,
            _ => return None,
        }
        Some(plate)
    }

    fn mount(
        &mut self,
        surface: Ref<SurfaceApi>,
        plate: Plate,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let drawing = cx.new(|_| Drawing::new(plate));
        self.view = Some(drawing.clone());
        open_view(surface, cx, move |_, _| drawing)
            .err()
            .map(|error| error.to_string())
    }

    fn changed(&mut self, plate: Plate, cx: &mut Context<Self>) {
        if let Some(view) = &self.view {
            view.update(cx, |drawing, cx| {
                drawing.plate = plate;
                cx.notify();
            });
        }
    }
}
