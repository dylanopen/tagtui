pub mod input;
pub mod quit;

use bevy::{MinimalPlugins, app::{App, Plugin, ScheduleRunnerPlugin, TaskPoolPlugin, Update}, diagnostic::FrameCountPlugin, ecs::{resource::Resource, system::ResMut}, time::TimePlugin};
use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::Rect, prelude::CrosstermBackend, style::Stylize, symbols::border, text::{Line, Text}, widgets::{Block, Paragraph, Widget}
};

use crate::{input::InputPlugin, quit::QuitPlugin};

const UPDATES_PER_SECOND: f64 = 60.0;

#[derive(Debug, Resource)]
pub struct Terminal(DefaultTerminal);

fn main() {
    let terminal = ratatui::init();

    App::new()
        .add_plugins(TaskPoolPlugin::default())
        .add_plugins(FrameCountPlugin)
        .add_plugins(ScheduleRunnerPlugin::run_loop(std::time::Duration::from_secs_f64(1.0 / UPDATES_PER_SECOND)))
        .add_plugins(TimePlugin)
        .insert_resource(Terminal(terminal))
        .add_plugins(InputPlugin)
        .add_plugins(QuitPlugin)
        .add_plugins(RenderPlugin)
        .run();

    ratatui::restore();
}

pub struct RenderPlugin;

impl Plugin for RenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, render_frame);
    }
}

fn render_frame(
    mut terminal: ResMut<Terminal>,
) {
    terminal.0.draw(|frame| {
        
    }).unwrap();
}

