use bevy::{app::{Plugin, Update}, ecs::{message::MessageWriter, schedule::IntoScheduleConfigs, system::Commands}, input::{common_conditions::input_just_pressed, keyboard::KeyCode}};

use crate::quit::QuitEvent;

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut bevy::prelude::App) {
        app.add_systems(Update, handle_key_q);
    }
}

fn handle_key_q(
    mut commands: Commands,
) {
    // TODO: check if 'q' key is pressed
    commands.trigger(QuitEvent);
}

