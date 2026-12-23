//! Pictures embedded in the program.

use std::cell::OnceCell;

use atlas_ui::{Image, gfx};

pub fn author() -> Image {
    thread_local!(static A: OnceCell<Image> = const { OnceCell::new() });
    A.with(|c| {
        c.get_or_init(|| Image::new(gfx::decode_image(include_bytes!("../assets/author.jpg")).unwrap_or_default()))
            .clone()
    })
}
