pub mod material;

use bevy::{
    camera::ViewportConversionError,
    input::common_conditions::input_just_pressed,
    math::NormedVectorSpace,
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

    commands
        .entity(entity)
        .observe(local_view_translate_on_press)
        .observe(local_view_scale_on_drag)
        .observe(apply_local_view_scale_on_drag_end);
}

fn local_view_translate_on_press(
    on_press: On<Pointer<Press>>,
    mut commands: Commands,
    images: Res<Assets<Image>>,
    fractal_image: Res<FractalImage>,
    camera: Single<&Camera>,
) -> Result {
    if on_press.button == PointerButton::Secondary {
        let image = images
            .get(fractal_image.texture.id())
            .ok_or("No texture found in FractalImage")?;
        let viewport_rect = camera
            .logical_viewport_rect()
            .ok_or(ViewportConversionError::NoViewportSize)?;
        let uv = on_press.pointer_location.position / viewport_rect.size();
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

fn local_view_scale_on_drag(
    on_drag: On<Pointer<Drag>>,
    mut visualizer_materials: ResMut<Assets<FractalVisualizerMaterial>>,
    fractal_visualizer: Res<FractalVisualizer>,
) {
    if on_drag.button == PointerButton::Secondary
        && let Some(mut material) = visualizer_materials.get_mut(fractal_visualizer.material.id())
    {
        let norm = on_drag.distance.norm() / 100.;
        let direction = on_drag.distance.x.signum();
        material.local_view.scale = norm.powf(direction);
    }
}

fn apply_local_view_scale_on_drag_end(
    on_drag_end: On<Pointer<DragEnd>>,
    inputs: Res<ButtonInput<KeyCode>>,
    mut visualizer_materials: ResMut<Assets<FractalVisualizerMaterial>>,
    fractal_visualizer: Res<FractalVisualizer>,
) {
    if on_drag_end.button == PointerButton::Secondary
        && let Some(mut material) = visualizer_materials.get_mut(fractal_visualizer.material.id())
    {
        if inputs.pressed(KeyCode::ControlLeft) {
            let norm = on_drag_end.distance.norm() / 100.;
            let direction = on_drag_end.distance.x.signum();
            material.local_view.size *= norm.powf(direction);
        }
        material.local_view.scale = 1.;
    }
}

fn toggle_local_view_tiling(
    mut visualizer_materials: ResMut<Assets<FractalVisualizerMaterial>>,
    fractal_visualizer: Res<FractalVisualizer>,
) {
    if let Some(mut material) = visualizer_materials.get_mut(fractal_visualizer.material.id()) {
        material.local_view.toggle_tiling();
    }
}
