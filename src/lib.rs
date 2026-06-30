use bevy::{
    camera::ViewportConversionError,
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
            .add_systems(Startup, setup)
            .add_observer(pan_on_drag);
    }
}

fn setup(mut commands: Commands, window: Single<&Window>) {
    let window_size = window.size();
    let ratio = window_size.x / window_size.y;
    let region = Region::new(vec2(-ratio, 1.), vec2(ratio, -1.));
    commands.spawn((Camera2d, FullscreenFractal { region }));
}

fn pan_on_drag(
    on_drag: On<Pointer<Drag>>,
    camera: Single<&Camera>,
    mut fractal: Single<&mut FullscreenFractal>,
) -> Result {
    let viewport_rect = camera
        .logical_viewport_rect()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let delta_relative = on_drag.delta / viewport_rect.size();
    let translation = delta_relative * fractal.region.size() * Vec2::NEG_ONE;
    fractal.region.translate(translation);
    Ok(())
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

    fn size(&self) -> Vec2 {
        self.max - self.min
    }

    fn translate(&mut self, translation: Vec2) {
        self.min += translation;
        self.max += translation;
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
