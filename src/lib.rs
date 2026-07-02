pub mod fractal_compute;
pub mod fractal_visualizer;

use std::time::Instant;

use bevy::{
    asset::RenderAssetUsages,
    camera::ViewportConversionError,
    prelude::*,
    render::{
        gpu_readback::{Readback, ReadbackComplete},
        render_resource::{TextureFormat, TextureUsages},
    },
    window::PrimaryWindow,
};

use crate::{
    fractal_compute::{FractalComputePlugin, FractalImage, FractalUniforms, SIZE},
    fractal_visualizer::{FractalVisualizer, FractalVisualizerMaterial, FractalVisualizerPlugin},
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
        app.add_plugins((FractalComputePlugin, FractalVisualizerPlugin))
            .init_resource::<Region>()
            .init_resource::<IdleTime>()
            .add_systems(Startup, setup)
            .add_systems(Update, update_fractal);
    }
}

#[derive(Resource, Clone, Copy)]
struct Region {
    origin: Vec2,
    offset: Vec2,
    zoom: f32,
}

impl Default for Region {
    fn default() -> Self {
        Self {
            origin: INITIAL_ORIGIN,
            offset: Vec2::ZERO,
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

#[derive(Resource, Deref, DerefMut)]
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

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    region: Res<Region>,
    window_query: Single<(Entity, &Window), With<PrimaryWindow>>,
) {
    let (entity, window) = window_query.into_inner();

    commands
        .entity(entity)
        .observe(pan_on_drag)
        .observe(apply_pan_on_drag_end)
        .observe(zoom_on_scroll)
        .observe(view_slice_on_click);

    let half_size = region.zoomed_viewport_half_size(window.size());
    let bounds = Rect::from_center_half_size(region.origin, half_size);

    let mut image = Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba32Float, None);
    image.asset_usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;
    image.texture_descriptor.usage =
        TextureUsages::COPY_SRC | TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING;
    let image = images.add(image);

    commands.insert_resource(FractalImage { texture: image });
    commands.insert_resource(FractalUniforms {
        min: bounds.min,
        max: bounds.max,
        idle_level: 0.,
    });

    commands.spawn(Camera2d);
}

fn update_fractal(
    region: Res<Region>,
    mut fractal: ResMut<FractalUniforms>,
    idle_time: Res<IdleTime>,
    camera: Single<&Camera>,
) -> Result {
    fractal.idle_level = idle_time.idle_level();

    let viewport_rect = camera
        .logical_viewport_rect()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let half_size = region.zoomed_viewport_half_size(viewport_rect.size());
    let bounds = Rect::from_center_half_size(region.origin, half_size);
    fractal.min = bounds.min + region.offset;
    fractal.max = bounds.max + region.offset;

    Ok(())
}

fn pan_on_drag(
    on_drag: On<Pointer<Drag>>,
    mut region: ResMut<Region>,
    fractal: Res<FractalUniforms>,
    mut idle_time: ResMut<IdleTime>,
    camera: Single<&Camera>,
) -> Result {
    if on_drag.button == PointerButton::Primary {
        **idle_time = Instant::now();

        let viewport_rect = camera
            .logical_viewport_rect()
            .ok_or(ViewportConversionError::NoViewportSize)?;
        let distance = on_drag.distance / viewport_rect.size() * fractal.region_size();
        region.offset = distance * FLIP_X;
    }

    Ok(())
}

fn apply_pan_on_drag_end(
    on_drag_end: On<Pointer<DragEnd>>,
    mut region: ResMut<Region>,
    fractal: Res<FractalUniforms>,
    mut idle_time: ResMut<IdleTime>,
    camera: Single<&Camera>,
) -> Result {
    if on_drag_end.button == PointerButton::Primary {
        **idle_time = Instant::now();

        let viewport_rect = camera
            .logical_viewport_rect()
            .ok_or(ViewportConversionError::NoViewportSize)?;
        let distance = on_drag_end.distance / viewport_rect.size() * fractal.region_size();
        region.origin += distance * FLIP_X;
        region.offset = Vec2::ZERO;
    }

    Ok(())
}

fn zoom_on_scroll(
    on_scroll: On<Pointer<Scroll>>,
    mut region: ResMut<Region>,
    fractal: Res<FractalUniforms>,
    mut idle_time: ResMut<IdleTime>,
    camera: Single<&Camera>,
) -> Result {
    **idle_time = Instant::now();

    // Update the zoom
    region.zoom += on_scroll.y * ZOOM_INCREMENT;
    // Relative target in the region bounds
    let ndc = camera.viewport_to_ndc(on_scroll.pointer_location.position)?;
    // Absolute target
    let target = fractal.region_midpoint() + ndc * fractal.region_half_size();
    // New region half size based on zoom
    let viewport_size = camera
        .logical_viewport_size()
        .ok_or(ViewportConversionError::NoViewportSize)?;
    let new_region_half_size = region.zoomed_viewport_half_size(viewport_size);
    // Update the origin
    region.origin = target - ndc * new_region_half_size;

    Ok(())
}

fn view_slice_on_click(
    on_click: On<Pointer<Click>>,
    mut commands: Commands,
    images: Res<Assets<Image>>,
    fractal_image: Res<FractalImage>,
    camera: Single<&Camera>,
) -> Result {
    if on_click.button == PointerButton::Secondary {
        let image = images
            .get(fractal_image.texture.id())
            .ok_or("No texture found in FractalImage")?;
        let viewport_rect = camera
            .logical_viewport_rect()
            .ok_or(ViewportConversionError::NoViewportSize)?;
        let uv = on_click.pointer_location.position / viewport_rect.size();
        let pos = (image.size_f32() * uv).as_uvec2();
        let offset = (pos.x + pos.y * image.width()) as usize * 4;
        commands
            .spawn(Readback::texture(fractal_image.texture.clone()))
            .observe(
                move |on_readback: On<ReadbackComplete>,
                      mut commands: Commands,
                      mut visualizer_materials: ResMut<Assets<FractalVisualizerMaterial>>,
                      fractal_visualizer: Res<FractalVisualizer>| {
                    commands.entity(on_readback.entity).try_despawn();

                    let values: Vec<f32> = on_readback.to_shader_type();
                    let value = vec4(
                        values[offset],
                        values[offset + 1],
                        values[offset + 2],
                        values[offset + 3],
                    );

                    println!("{}", value);

                    if let Some(mut material) =
                        visualizer_materials.get_mut(fractal_visualizer.material.id())
                    {
                        material.local_view.origin = value;
                    }
                },
            );
    }

    Ok(())
}
