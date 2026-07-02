use std::borrow::Cow;

use bevy::{
    asset::RenderAssetUsages,
    core_pipeline::schedule::camera_driver,
    material::descriptor::{
        BindGroupLayoutDescriptor, CachedComputePipelineId, ComputePipelineDescriptor,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderStartup, RenderSystems,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_asset::RenderAssets,
        render_resource::{
            BindGroup, BindGroupEntries, BindGroupLayoutEntries, CachedPipelineState,
            ComputePassDescriptor, PipelineCache, ShaderStages, ShaderType, StorageTextureAccess,
            TextureFormat, TextureUsages, UniformBuffer,
            binding_types::{texture_storage_2d, uniform_buffer},
        },
        renderer::{RenderContext, RenderDevice, RenderQueue},
        texture::GpuImage,
    },
    shader::ShaderCacheError,
    window::PrimaryWindow,
};

use crate::fractal::{IdleTime, Region};

const SHADER_ASSET_PATH: &str = "shaders/fractal_compute.wgsl";

const SIZE: UVec2 = UVec2::new(1920, 1080);
const WORKGROUP_SIZE: u32 = 8;

pub struct FractalComputePlugin;

impl Plugin for FractalComputePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ExtractResourcePlugin::<FractalImage>::default(),
            ExtractResourcePlugin::<FractalUniforms>::default(),
        ))
        .add_systems(Startup, setup);
        let render_app = app.sub_app_mut(RenderApp);
        render_app
            .init_resource::<FractalComputeState>()
            .add_systems(RenderStartup, init_fractal_compute_pipeline)
            .add_systems(
                Render,
                prepare_bind_group.in_set(RenderSystems::PrepareBindGroups),
            )
            .add_systems(Render, update.in_set(RenderSystems::Prepare))
            .add_systems(RenderGraph, fractal_compute.before(camera_driver));
    }
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    region: Res<Region>,
    idle_time: Res<IdleTime>,
    window: Single<&Window, With<PrimaryWindow>>,
) {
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
        idle_level: idle_time.idle_level(),
    });
}

#[derive(Resource, Clone, ExtractResource)]
pub struct FractalImage {
    pub texture: Handle<Image>,
}

#[derive(Resource, Clone, Copy, PartialEq, Default, ExtractResource, ShaderType)]
pub struct FractalUniforms {
    pub min: Vec2,
    pub max: Vec2,
    pub idle_level: f32,
}

impl FractalUniforms {
    pub fn region_size(&self) -> Vec2 {
        self.max - self.min
    }

    pub fn region_half_size(&self) -> Vec2 {
        (self.max - self.min) * 0.5
    }

    pub fn region_midpoint(&self) -> Vec2 {
        (self.max + self.min) * 0.5
    }
}

#[derive(Resource)]
struct FractalComputePipeline {
    texture_bind_group_layout: BindGroupLayoutDescriptor,
    update_pipeline: CachedComputePipelineId,
}

fn init_fractal_compute_pipeline(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    pipeline_cache: Res<PipelineCache>,
) {
    let texture_bind_group_layout = BindGroupLayoutDescriptor::new(
        "FractalComputeImage",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::COMPUTE,
            (
                texture_storage_2d(TextureFormat::Rgba32Float, StorageTextureAccess::WriteOnly),
                uniform_buffer::<FractalUniforms>(false),
            ),
        ),
    );
    let shader = asset_server.load(SHADER_ASSET_PATH);
    let update_pipeline = pipeline_cache.queue_compute_pipeline(ComputePipelineDescriptor {
        layout: vec![texture_bind_group_layout.clone()],
        shader,
        entry_point: Some(Cow::from("update")),
        ..default()
    });
    commands.insert_resource(FractalComputePipeline {
        texture_bind_group_layout,
        update_pipeline,
    });
}

#[derive(Resource)]
struct FractalImageBindGroup(BindGroup);

fn prepare_bind_group(
    mut commands: Commands,
    pipeline: Res<FractalComputePipeline>,
    gpu_images: Res<RenderAssets<GpuImage>>,
    fractal_image: Res<FractalImage>,
    fractal_uniforms: Res<FractalUniforms>,
    render_device: Res<RenderDevice>,
    pipeline_cache: Res<PipelineCache>,
    queue: Res<RenderQueue>,
) {
    let view = gpu_images.get(&fractal_image.texture).unwrap();
    // TODO: Compare uniform buffer with push constants.
    let mut uniform_buffer = UniformBuffer::from(fractal_uniforms.into_inner());
    uniform_buffer.write_buffer(&render_device, &queue);
    let bind_group = render_device.create_bind_group(
        None,
        &pipeline_cache.get_bind_group_layout(&pipeline.texture_bind_group_layout),
        &BindGroupEntries::sequential((&view.texture_view, &uniform_buffer)),
    );
    commands.insert_resource(FractalImageBindGroup(bind_group));
}

#[derive(Resource, Default)]
enum FractalComputeState {
    #[default]
    Loading,
    Update,
}

fn update(
    pipeline: Res<FractalComputePipeline>,
    pipeline_cache: Res<PipelineCache>,
    mut state: ResMut<FractalComputeState>,
) {
    match *state {
        FractalComputeState::Loading => {
            match pipeline_cache.get_compute_pipeline_state(pipeline.update_pipeline) {
                CachedPipelineState::Ok(_) => {
                    *state = FractalComputeState::Update;
                }
                CachedPipelineState::Err(ShaderCacheError::ShaderNotLoaded(_)) => {}
                CachedPipelineState::Err(err) => {
                    panic!("Initializing assets/{SHADER_ASSET_PATH}:\n{err}")
                }
                _ => {}
            }
        }
        FractalComputeState::Update => {}
    }
}

fn fractal_compute(
    mut render_context: RenderContext,
    bind_group: Res<FractalImageBindGroup>,
    pipeline_cache: Res<PipelineCache>,
    pipeline: Res<FractalComputePipeline>,
    state: Res<FractalComputeState>,
    fractal_uniforms: Res<FractalUniforms>,
    mut prev_uniforms: Local<FractalUniforms>,
) {
    match *state {
        FractalComputeState::Loading => {}
        FractalComputeState::Update => {
            if *fractal_uniforms != *prev_uniforms {
                *prev_uniforms = *fractal_uniforms;

                let mut pass = render_context
                    .command_encoder()
                    .begin_compute_pass(&ComputePassDescriptor::default());

                let update_pipeline = pipeline_cache
                    .get_compute_pipeline(pipeline.update_pipeline)
                    .unwrap();
                pass.set_bind_group(0, &bind_group.0, &[]);
                pass.set_pipeline(update_pipeline);
                pass.dispatch_workgroups(SIZE.x / WORKGROUP_SIZE, SIZE.y / WORKGROUP_SIZE, 1);
            }
        }
    }
}
