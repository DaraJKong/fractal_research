use bevy::{
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
};

use crate::fractal_compute::FractalImage;

const SHADER_ASSET_PATH: &str = "shaders/visualizer.wgsl";

pub struct FractalVisualizerPlugin;

impl Plugin for FractalVisualizerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<FractalVisualizer>::default())
            .add_systems(PostStartup, setup);
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FractalVisualizer>>,
    fractal_image: Res<FractalImage>,
) {
    let mesh = meshes.add(Rectangle::new(1920., 1080.));
    let material = materials.add(FractalVisualizer {
        view_slice: 0.,
        texture: fractal_image.texture.clone(),
    });
    commands.spawn((Mesh2d(mesh), MeshMaterial2d(material)));
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct FractalVisualizer {
    #[uniform(0)]
    view_slice: f32,
    #[texture(1)]
    #[sampler(2)]
    texture: Handle<Image>,
}

impl Material2d for FractalVisualizer {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
