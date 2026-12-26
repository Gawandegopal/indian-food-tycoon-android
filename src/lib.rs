pub mod economy;
pub mod game;
pub mod save;
mod juice;
mod ui;
mod view;

use bevy::{prelude::*, window::WindowResolution};

pub fn run() {
    let path = save::save_path();
    let data = save::load(&path);
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Indian Food Tycoon".into(),
                resolution: WindowResolution::new(1280.0, 720.0),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(data)
        .insert_resource(save::SavePath(path))
        .add_plugins((game::GamePlugin, view::ViewPlugin, ui::UiPlugin, juice::JuicePlugin, save::AutoSavePlugin))
        .run();
}

// Android entry point.
#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    run();
}
