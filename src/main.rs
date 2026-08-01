use bevy::prelude::*;
mod core;

fn main() {
    App::new()
        .add_plugins(core::window::WindowModulePlugin)
        .run();
}
