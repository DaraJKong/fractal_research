use bevy::{
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
    sprite_render::Material2d,
};

const SHADER_ASSET_PATH: &str = "shaders/visualizer.wgsl";

#[derive(ShaderType, Debug, Clone)]
pub struct ValueLocalView {
    pub origin: Vec4,
    pub size: Vec4,
    pub scale: f32,
    pub tile: f32,
}

impl Default for ValueLocalView {
    fn default() -> Self {
        Self {
            origin: Vec4::ZERO,
            size: Vec4::ONE,
            scale: 1.,
            tile: 0.,
        }
    }
}

impl ValueLocalView {
    pub fn toggle_tiling(&mut self) {
        self.tile = 1. - self.tile;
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
