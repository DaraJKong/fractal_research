use std::time::Instant;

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

pub const FLIP_X: Vec2 = vec2(-1.0, 1.0);
pub const FLIP_Y: Vec2 = vec2(1.0, -1.0);

const DEFAULT_HALF_HEIGHT: f32 = 1.0;

const ZOOM_SCALE: f32 = 2.0;
const ZOOM_INCREMENT: f32 = -0.1;

const INITIAL_ORIGIN: Vec2 = Vec2::ZERO;
const INITIAL_ZOOM: f32 = 0.0;

const IDLE_FACTOR: f32 = 0.5;
const IDLE_BASE: f32 = 2.0;
const MAX_IDLE_LEVEL: f32 = 1.0;

pub struct FractalOfEverythingPlugin;

impl Plugin for FractalOfEverythingPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FullscreenMaterialPlugin::<FullscreenFractal>::default())
            .init_resource::<Region>()
            .add_systems(Startup, setup)
            .add_systems(Update, update_fullscreen_fractal)
            .add_observer(pan_on_drag)
            .add_observer(apply_pan_on_drag_end)
            .add_observer(zoom_on_scroll);
    }
}

#[derive(Resource, Clone, Copy)]
struct Region {
    origin: Vec2,
    zoom: f32,
}

impl Default for Region {
    fn default() -> Self {
        Self {
            origin: INITIAL_ORIGIN,
            zoom: INITIAL_ZOOM,
        }
    }
}

impl Region {
    fn zoomed_viewport_half_size(&self, viewport_size: Vec2) -> Vec2 {
        let ratio = viewport_size.x / viewport_size.y;
        let half_height = DEFAULT_HALF_HEIGHT * ZOOM_SCALE.powf(self.zoom);
        let half_width = half_height * ratio;
        vec2(half_width, half_height)
    }
}

#[derive(Component, Deref, DerefMut)]
struct IdleTime(Instant);

impl Default for IdleTime {
    fn default() -> Self {
        Self(Instant::now())
    }
}

impl IdleTime {
    fn idle_level(&self) -> f32 {
        let elapsed = self.elapsed().as_secs_f32();
        (elapsed / IDLE_FACTOR)
            .log(IDLE_BASE)
            .max(0.)
            .ceil()
            .min(MAX_IDLE_LEVEL)
    }
}

fn setup(mut commands: Commands, region: Res<Region>, window: Single<&Window>) {
    let half_size = region.zoomed_viewport_half_size(window.size());
    let bounds = Rect::from_center_half_size(region.origin, half_size);
    commands.spawn((
        Camera2d,
        FullscreenFractal {
            min: bounds.min,
            max: bounds.max,
            idle_level: 0.,
        },
    ));
}

fn update_fullscreen_fractal(
    region: Res<Region>,
    camera: Single<&Camera>,
    fractal_query: Single<(&mut FullscreenFractal, &Transform, &IdleTime)>,
) -> Result {
    let (mut fractal, transform, idle_time) = fractal_query.into_inner();
    fractal.idle_level = idle_time.idle_level();

    let viewport_rect = camera
        .logical_viewport_rect()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let half_size = region.zoomed_viewport_half_size(viewport_rect.size());
    let bounds = Rect::from_center_half_size(region.origin, half_size);
    let offset = transform.translation.xy();
    fractal.min = bounds.min + offset;
    fractal.max = bounds.max + offset;

    Ok(())
}

fn pan_on_drag(
    on_drag: On<Pointer<Drag>>,
    camera: Single<&Camera>,
    fractal_query: Single<(&FullscreenFractal, &mut Transform, &mut IdleTime)>,
) -> Result {
    let (fractal, mut transform, mut idle_time) = fractal_query.into_inner();
    **idle_time = Instant::now();

    let viewport_rect = camera
        .logical_viewport_rect()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let distance = on_drag.distance / viewport_rect.size() * fractal.size();
    transform.translation = (distance * FLIP_X).extend(0.);

    Ok(())
}

fn apply_pan_on_drag_end(
    on_drag_end: On<Pointer<DragEnd>>,
    mut region: ResMut<Region>,
    camera: Single<&Camera>,
    fractal_query: Single<(&FullscreenFractal, &mut Transform, &mut IdleTime)>,
) -> Result {
    let (fractal, mut transform, mut idle_time) = fractal_query.into_inner();
    **idle_time = Instant::now();

    let viewport_rect = camera
        .logical_viewport_rect()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let distance = on_drag_end.distance / viewport_rect.size() * fractal.size();
    region.origin += distance * FLIP_X;
    transform.translation = Vec3::ZERO;

    Ok(())
}

fn zoom_on_scroll(
    on_scroll: On<Pointer<Scroll>>,
    mut region: ResMut<Region>,
    camera: Single<&Camera>,
    fractal_query: Single<(&FullscreenFractal, &mut IdleTime)>,
) -> Result {
    let (fractal, mut idle_time) = fractal_query.into_inner();
    **idle_time = Instant::now();

    // Update the zoom
    region.zoom += on_scroll.y * ZOOM_INCREMENT;
    // Relative target in the region bounds
    let ndc = camera.viewport_to_ndc(on_scroll.pointer_location.position)?;
    // Absolute target
    let target = fractal.midpoint() + ndc * fractal.half_size();
    // New region half size based on zoom
    let viewport_size = camera
        .logical_viewport_size()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let new_region_half_size = region.zoomed_viewport_half_size(viewport_size);
    // Update the origin
    region.origin = target - ndc * new_region_half_size;

    Ok(())
}

#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[require(Transform, IdleTime)]
struct FullscreenFractal {
    min: Vec2,
    max: Vec2,
    idle_level: f32,
}

impl FullscreenFractal {
    fn size(&self) -> Vec2 {
        self.max - self.min
    }

    fn half_size(&self) -> Vec2 {
        (self.max - self.min) * 0.5
    }

    fn midpoint(&self) -> Vec2 {
        (self.max + self.min) * 0.5
    }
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
