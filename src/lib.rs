#![feature(iter_map_windows)]

pub mod fractal;
pub mod utils;
pub mod visualizer;

use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
    window::WindowMode,
};

use crate::{fractal::FractalPlugin, visualizer::FractalVisualizerPlugin};

pub const FLIP_X: Vec2 = vec2(-1.0, 1.0);
pub const FLIP_Y: Vec2 = vec2(1.0, -1.0);

pub const DEFAULT_HALF_HEIGHT: f32 = 1.0;

pub const ZOOM_SCALE: f32 = 2.0;
pub const ZOOM_INCREMENT: f32 = -0.1;

pub const INITIAL_ORIGIN: Vec2 = Vec2::ZERO;
pub const INITIAL_ZOOM: f32 = 0.0;

pub const IDLE_FACTOR: f32 = 0.5;
pub const IDLE_BASE: f32 = 2.0;
pub const MAX_IDLE_LEVEL: f32 = 1.0;

pub struct FractalOfEverythingPlugin;

impl Plugin for FractalOfEverythingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                    ..default()
                }),
                ..default()
            }),
            FeathersPlugins,
        ))
        .insert_resource(UiTheme(create_dark_theme()))
        .add_plugins((FractalPlugin, FractalVisualizerPlugin))
        .add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}
