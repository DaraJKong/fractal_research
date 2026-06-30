use bevy::{
    core_pipeline::{
        Core2d, Core2dSystems,
        fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    },
    ecs::{
        schedule::{ScheduleConfigs, ScheduleLabel},
        system::BoxedSystem,
    },
    prelude::*,
    render::{extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

pub struct FractalOfEverythingPlugin;

impl Plugin for FractalOfEverythingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<FullscreenFractal>::default())
            .add_systems(Startup, setup);
    }
}

fn setup(mut commands: Commands, window: Single<&Window>) {
    let window_size = window.size();
    let ratio = window_size.x / window_size.y * 2.;
    let region = Region::new(vec2(-ratio, 2.), vec2(ratio, -2.));
    commands.spawn((Camera2d, FullscreenFractal { region }));
}

#[derive(ShaderType, Clone, Copy, Default)]
struct Region {
    min: Vec2,
    max: Vec2,
}

impl Region {
    fn new(min: Vec2, max: Vec2) -> Self {
        Self { min, max }
    }
}

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
struct FullscreenFractal {
    region: Region,
}

impl FullscreenMaterial for FullscreenFractal {
    fn fragment_shader() -> ShaderRef {
        "shaders/fractal.wgsl".into()
    }

    fn schedule() -> impl ScheduleLabel + Clone {
        Core2d
    }

    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system
            .in_set(Core2dSystems::PostProcess)
            .before(bevy::core_pipeline::tonemapping::tonemapping)
    }
}
