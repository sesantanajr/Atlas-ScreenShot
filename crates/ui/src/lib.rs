//! Small interface toolkit for Windows built on Direct2D and DirectWrite.
//!
//! A view is a tree of [`Node`]s rebuilt whenever the application state changes. [`Ui`] lays it out, paints it, keeps the
//! transient state (hover, focus, scroll, animations, text editing) and turns input into application messages.

pub mod edit;
pub mod geom;
pub mod gfx;
pub mod headless;
pub mod icons;
#[rustfmt::skip]
mod icons_data;
pub mod layout;
pub mod node;
pub mod painter;
pub mod text;
pub mod theme;
pub mod ui;
mod uia;
pub mod view;
pub mod window;

pub use geom::*;
pub use gfx::{Driver, Gfx, Image, Pixels};
pub use icons::Icon;
pub use node::*;
pub use painter::{Canvas, Fill, Filter, Hole, Painter, Shadow, Under};
pub use text::{Align, Face, TextBlock, TextStyle};
pub use theme::Theme;
pub use ui::{Accessible, Clipboard, MemoryClipboard, Output, Ui, vk};
pub use view::{Event, Host, Info, View};
pub use window::{At, Frame, Options, Window};
