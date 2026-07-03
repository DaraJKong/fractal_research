pub mod material;

use bevy::{
    camera::ViewportConversionError,
    input::common_conditions::input_just_pressed,
    prelude::*,
    render::gpu_readback::{Readback, ReadbackComplete},
    sprite_render::Material2dPlugin,
    window::PrimaryWindow,
};

use crate::{
    fractal::compute::FractalImage,
    visualizer::material::{FractalVisualizerMaterial, ValueLocalView},
};

pub struct FractalVisualizerPlugin;

impl Plugin for FractalVisualizerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FractalVisualizer>()
            .add_plugins(Material2dPlugin::<FractalVisualizerMaterial>::default())
            .add_systems(PostStartup, setup)
            .add_systems(
                Update,
                toggle_local_view_tiling.run_if(input_just_pressed(KeyCode::KeyT)),
            );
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
    window_query: Single<(Entity, &Window), With<PrimaryWindow>>,
) {
    let (entity, window) = window_query.into_inner();

    fractal_visualizer.mesh = meshes.add(Rectangle::new(window.width(), window.height()));
    fractal_visualizer.material = materials.add(FractalVisualizerMaterial {
        local_view: ValueLocalView::default(),
        texture: fractal_image.texture.clone(),
    });
    commands.spawn((
        Mesh2d(fractal_visualizer.mesh.clone()),
        MeshMaterial2d(fractal_visualizer.material.clone()),
    ));

    commands.entity(entity).observe(view_slice_on_click);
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
                      fractal_visualizer: Res<FractalVisualizer>,
                      mut already_read: Local<bool>| {
                    if !*already_read {
                        *already_read = true;

                        commands.entity(on_readback.entity).despawn();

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
                    }
                },
            );
    }

    Ok(())
}

fn toggle_local_view_tiling(
    mut visualizer_materials: ResMut<Assets<FractalVisualizerMaterial>>,
    fractal_visualizer: Res<FractalVisualizer>,
) {
    if let Some(mut material) = visualizer_materials.get_mut(fractal_visualizer.material.id()) {
        material.local_view.toggle_tiling();
    }
}
