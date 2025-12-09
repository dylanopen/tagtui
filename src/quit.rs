use bevy::{app::Plugin, ecs::{event::Event, message::{Message, MessageReader}, observer::On}};

#[derive(Event)]
pub struct QuitEvent;

pub struct QuitPlugin;

impl Plugin for QuitPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.add_observer(quit_observer);
    }
}

fn quit_observer(
    mut quit_messages: On<QuitEvent>,
) {
    std::process::exit(0);
}

