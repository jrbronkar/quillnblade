use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::ImageSampler;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin, MeshMaterial2d};
use bevy::window::PrimaryWindow;

use crate::camera::{MainWorldCamera, PlayerRig};

/// Unified low-resolution painterly pixel buffer dimensions (16:9).
pub const LOW_RES_WIDTH: u32 = 480;
pub const LOW_RES_HEIGHT: u32 = 270;

/// Dedicated RenderLayer for the fullscreen post-process quad so the 3D world camera never sees it.
const POST_PROCESS_LAYER: usize = 31;

#[derive(ShaderType, Debug, Clone, Copy)]
pub struct PainterlyParams {
    pub dive_t: f32,
    pub darkness: f32,
    pub time: f32,
    pub _pad: f32,
    pub resolution: Vec2,
    pub _pad2: Vec2,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PainterlyPostMaterial {
    #[uniform(0)]
    pub params: PainterlyParams,
    #[texture(1)]
    #[sampler(2)]
    pub scene_texture: Handle<Image>,
}

impl Material2d for PainterlyPostMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/painterly_post.wgsl".into()
    }
}

#[derive(Component)]
struct PostProcessQuad;

#[derive(Resource)]
struct PostMaterialHandle(Handle<PainterlyPostMaterial>);

pub struct PostProcessPlugin;

impl Plugin for PostProcessPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(Material2dPlugin::<PainterlyPostMaterial>::default())
            .add_systems(Startup, setup_low_res_camera_pipeline)
            .add_systems(Update, (update_post_material_uniforms, fit_quad_to_window));
    }
}

fn setup_low_res_camera_pipeline(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut post_materials: ResMut<Assets<PainterlyPostMaterial>>,
) {
    // 1. Create the offscreen 480x270 low-res render target with nearest-neighbor pixel sampling
    let size = Extent3d {
        width: LOW_RES_WIDTH,
        height: LOW_RES_HEIGHT,
        depth_or_array_layers: 1,
    };
    let mut render_image = Image::new_fill(
        size,
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Bgra8UnormSrgb,
        RenderAssetUsages::default(),
    );
    render_image.texture_descriptor.usage =
        TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::RENDER_ATTACHMENT;
    render_image.sampler = ImageSampler::nearest();

    let render_target_handle = images.add(render_image);

    // 2. Spawn the main unified 3D/2D world camera rendering into the 480x270 pixel buffer
    commands.spawn((
        Camera3d::default(),
        Tonemapping::ReinhardLuminance,
        Camera {
            order: 0,
            target: RenderTarget::Image(render_target_handle.clone().into()),
            clear_color: ClearColorConfig::Custom(Color::srgb(0.46, 0.52, 0.56)),
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: 22.0_f32.to_radians(),
            near: 0.08,
            far: 1400.0,
            ..default()
        }),
        DistanceFog {
            color: Color::srgba(0.48, 0.54, 0.56, 0.15),
            falloff: FogFalloff::Exponential { density: 0.0006 },
            ..default()
        },
        Transform::from_xyz(0.0, 95.0, 120.0),
        MainWorldCamera,
    ));

    // 3. Create the painterly post-process Material2d bound to the low-res render target
    let post_mat = post_materials.add(PainterlyPostMaterial {
        params: PainterlyParams {
            dive_t: 0.0,
            darkness: 0.12,
            time: 0.0,
            _pad: 0.0,
            resolution: Vec2::new(LOW_RES_WIDTH as f32, LOW_RES_HEIGHT as f32),
            _pad2: Vec2::ZERO,
        },
        scene_texture: render_target_handle,
    });
    commands.insert_resource(PostMaterialHandle(post_mat.clone()));

    // 4. Spawn the fullscreen 2D presentation quad + camera on POST_PROCESS_LAYER
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(post_mat),
        Transform::from_scale(Vec3::new(1280.0, 720.0, 1.0)),
        RenderLayers::layer(POST_PROCESS_LAYER),
        PostProcessQuad,
    ));

    commands.spawn((
        Camera2d,
        IsDefaultUiCamera,
        Tonemapping::None,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        RenderLayers::layer(POST_PROCESS_LAYER),
    ));
}

fn update_post_material_uniforms(
    time: Res<Time>,
    rig: Res<PlayerRig>,
    handle: Res<PostMaterialHandle>,
    mut materials: ResMut<Assets<PainterlyPostMaterial>>,
) {
    if let Some(mat) = materials.get_mut(&handle.0) {
        mat.params.dive_t = rig.eased_dive();
        mat.params.darkness = rig.smoothed_darkness;
        mat.params.time = time.elapsed_secs();
    }
}

/// Scales the fullscreen low-res display quad cleanly to match any window size.
fn fit_quad_to_window(
    window_q: Query<&Window, With<PrimaryWindow>>,
    mut quad_q: Query<&mut Transform, With<PostProcessQuad>>,
) {
    let (Ok(window), Ok(mut quad_tf)) = (window_q.single(), quad_q.single_mut()) else {
        return;
    };
    let w = window.width().max(1.0);
    let h = window.height().max(1.0);
    quad_tf.scale = Vec3::new(w, h, 1.0);
}
