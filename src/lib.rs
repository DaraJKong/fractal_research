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

const ZOOM_FACTOR: f32 = 0.9;

pub struct FractalOfEverythingPlugin;

impl Plugin for FractalOfEverythingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<FullscreenFractal>::default())
            .add_systems(Startup, setup)
            .add_observer(pan_on_drag)
            .add_observer(zoom_on_scroll);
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

fn zoom_on_scroll(
    on_scroll: On<Pointer<Scroll>>,
    camera: Single<&Camera>,
    mut fractal: Single<&mut FullscreenFractal>,
) -> Result {
    let viewport_rect = camera
        .logical_viewport_rect()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let pos_relative = on_scroll.pointer_location.position / viewport_rect.size();
    let mut size = fractal.region.size();
    let pos = fractal.region.min + pos_relative * size;
    size *= ZOOM_FACTOR.powf(on_scroll.y);
    let new_pos_distance = pos_relative * size;
    fractal.region.min = pos - new_pos_distance;
    fractal.region.max = fractal.region.min + size;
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
