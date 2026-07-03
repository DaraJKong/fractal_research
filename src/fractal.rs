pub mod compute;

use std::{iter, time::Instant};

use bevy::{
    camera::ViewportConversionError,
    input::common_conditions::input_just_pressed,
    platform::collections::HashSet,
    prelude::*,
    render::gpu_readback::{Readback, ReadbackComplete},
    window::PrimaryWindow,
};
use divisors::get_divisors;

use crate::{
    DEFAULT_HALF_HEIGHT, FLIP_X, IDLE_BASE, IDLE_FACTOR, INITIAL_ORIGIN, INITIAL_ZOOM,
    MAX_IDLE_LEVEL, ZOOM_INCREMENT, ZOOM_SCALE,
    fractal::compute::{FractalComputePlugin, FractalImage, FractalUniforms},
    utils::LinearRegression,
};

pub struct FractalPlugin;

impl Plugin for FractalPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FractalComputePlugin)
            .init_resource::<Region>()
            .init_resource::<IdleTime>()
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (
                    update_fractal,
                    approximate_fractal_dimension.run_if(input_just_pressed(KeyCode::KeyF)),
                ),
            );
    }
}

fn setup(mut commands: Commands, window: Single<Entity, With<PrimaryWindow>>) {
    commands
        .entity(*window)
        .observe(pan_on_drag)
        .observe(apply_pan_on_drag_end)
        .observe(zoom_on_scroll);
}

#[derive(Resource, Clone, Copy)]
pub struct Region {
    pub origin: Vec2,
    pub offset: Vec2,
    pub zoom: f32,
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
    pub fn zoomed_viewport_half_size(&self, viewport_size: Vec2) -> Vec2 {
        let ratio = viewport_size.x / viewport_size.y;
        let half_height = DEFAULT_HALF_HEIGHT * ZOOM_SCALE.powf(self.zoom);
        let half_width = half_height * ratio;
        vec2(half_width, half_height)
    }
}

#[derive(Resource, Deref, DerefMut)]
pub struct IdleTime(Instant);

impl Default for IdleTime {
    fn default() -> Self {
        Self(Instant::now())
    }
}

impl IdleTime {
    pub fn idle_level(&self) -> f32 {
        let elapsed = self.elapsed().as_secs_f32();
        (elapsed / IDLE_FACTOR)
            .log(IDLE_BASE)
            .max(0.)
            .ceil()
            .min(MAX_IDLE_LEVEL)
    }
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

fn approximate_fractal_dimension(
    mut commands: Commands,
    images: Res<Assets<Image>>,
    fractal_image: Res<FractalImage>,
) -> Result {
    let image = images
        .get(fractal_image.texture.id())
        .ok_or("No texture found in FractalImage")?;
    let size = image.size();
    commands
        .spawn(Readback::texture(fractal_image.texture.clone()))
        .observe(
            move |on_readback: On<ReadbackComplete>,
                  mut commands: Commands,
                  mut already_read: Local<bool>| {
                if !*already_read {
                    *already_read = true;

                    commands.entity(on_readback.entity).despawn();

                    let values: Vec<f32> = on_readback.to_shader_type();

                    let x_divisors = get_divisors(size.x);
                    let y_divisors = get_divisors(size.y);
                    let common_divisors: Vec<_> = iter::once(1)
                        .chain(x_divisors.into_iter().filter(|d| y_divisors.contains(d)))
                        .collect();

                    let mut scales: Vec<HashSet<(u32, u32)>> =
                        (0..common_divisors.len()).map(|_| HashSet::new()).collect();

                    for y in 0..size.y {
                        for x in 0..size.x {
                            let mut in_set = true;
                            let offset = (x + y * size.x) as usize * 4;
                            for channel in &values[offset..(offset + 4)] {
                                in_set &= channel.is_finite();
                            }
                            if in_set {
                                for (index, divisor) in common_divisors.iter().enumerate() {
                                    let pos = (x / divisor, y / divisor);
                                    scales[index].insert(pos);
                                }
                            }
                        }
                    }

                    let slopes_counts: Vec<_> = common_divisors
                        .iter()
                        .zip(scales.iter())
                        .map(|(divisor, set)| {
                            let mass = set.len() as f32;
                            let scale_factor = (*divisor as f32).recip();
                            (scale_factor.log2(), mass.log2())
                        })
                        .collect();

                    let linear_regression = LinearRegression::solve(slopes_counts.as_slice());
                    let fractal_dimensions: Vec<_> = slopes_counts
                        .into_iter()
                        .map_windows(|[a, b]| {
                            let change = vec2(b.0, b.1) - vec2(a.0, a.1);
                            change.y / change.x
                        })
                        .collect();

                    println!("Fractal dimension ~ {}\n", linear_regression.slope);
                    println!("Dimensions:\n{:?}\n", fractal_dimensions);
                }
            },
        );

    Ok(())
}
