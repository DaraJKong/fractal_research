use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
};

use crate::fractal_compute::FractalImage;

const SHADER_ASSET_PATH: &str = "shaders/visualizer.wgsl";

pub struct FractalVisualizerPlugin;

impl Plugin for FractalVisualizerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FractalVisualizer>()
            .add_plugins(Material2dPlugin::<FractalVisualizerMaterial>::default())
            .add_systems(PostStartup, setup);
    }
}

#[derive(Resource, Default)]
pub struct FractalVisualizer {
    pub mesh: Handle<Mesh>,
    pub material: Handle<FractalVisualizerMaterial>,
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<FractalVisualizerMaterial>>,
    mut fractal_visualizer: ResMut<FractalVisualizer>,
    fractal_image: Res<FractalImage>,
) {
    fractal_visualizer.mesh = meshes.add(Rectangle::new(1920., 1080.));
    fractal_visualizer.material = materials.add(FractalVisualizerMaterial {
        local_view: ValueLocalView::default(),
        texture: fractal_image.texture.clone(),
    });
    commands.spawn((
        Mesh2d(fractal_visualizer.mesh.clone()),
        MeshMaterial2d(fractal_visualizer.material.clone()),
    ));
}

#[derive(ShaderType, Debug, Clone)]
pub struct ValueLocalView {
    pub origin: Vec4,
    pub size: Vec4,
}

impl Default for ValueLocalView {
    fn default() -> Self {
        Self {
            origin: Vec4::ZERO,
            size: Vec4::ONE,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct FractalVisualizerMaterial {
    #[uniform(0)]
    pub local_view: ValueLocalView,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
}

impl Material2d for FractalVisualizerMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
