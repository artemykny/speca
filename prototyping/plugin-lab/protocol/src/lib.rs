//! Typed messages shared by the host and the Rust guest. JavaScript uses the
//! same method names and JSON argument objects through embedded_gpui_js.
use embedded_gpui::{Ref, data, interface, surface::SurfaceApi};

#[data]
#[derive(PartialEq, Eq)]
pub struct Plate {
    pub width: u32,
    pub depth: u32,
    pub thickness: u32,
    pub bore: bool,
    pub mounts: bool,
    pub finish: Finish,
}

#[data]
#[derive(PartialEq, Eq, Copy)]
pub enum Finish {
    Cobalt,
    Silver,
    Graphite,
}

#[data]
pub struct Description {
    pub api: u32,
    pub title: String,
    pub operations: Vec<String>,
}

/// The only entity capability a view receives. The host knows which guest
/// owns this endpoint and routes the operation back to its backend.
#[interface]
pub trait Host {
    fn invoke(&mut self, operation: String, cx: &mut gpui::Context<Self>);
}

#[interface]
pub trait PlatePlugin {
    fn describe(&mut self, cx: &mut gpui::Context<Self>) -> Description;

    // Callable even when no editor is open.
    fn edit(
        &mut self,
        plate: Plate,
        operation: String,
        cx: &mut gpui::Context<Self>,
    ) -> Option<Plate>;

    fn mount(
        &mut self,
        surface: Ref<SurfaceApi>,
        plate: Plate,
        cx: &mut gpui::Context<Self>,
    ) -> Option<String>;
    fn changed(&mut self, plate: Plate, cx: &mut gpui::Context<Self>);
}
