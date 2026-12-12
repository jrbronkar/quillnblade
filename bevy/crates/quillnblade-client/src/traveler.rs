use bevy::{
    app::AnimationSystems,
    gltf::{Gltf, GltfAssetLabel},
    math::Affine2,
    prelude::*,
    scene::SceneInstanceReady,
};

use crate::{camera::PlayerRig, pixel_art::PixelArtAssets};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Rook,
    Sable,
    Tern,
    Bram,
    Mira,
}

#[derive(Resource, Default)]
struct Cast([TravelerAssets; 5]);
const FPS: f32 = 10.0;
const POSES: usize = 12;
const CARD_SIZE: Vec3 = Vec3::new(2.25, 2.75, 1.0);

pub struct TravelerPlugin;

impl Plugin for TravelerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_traveler).add_systems(
            PostUpdate,
            (prepare_traveler, attach_models, render_travelers)
                .chain()
                .before(AnimationSystems)
                .before(TransformSystems::Propagate),
        );
    }
}

#[derive(Default)]
struct TravelerAssets {
    path: &'static str,
    gltf: Option<Handle<Gltf>>,
    strip: Option<Handle<Image>>,
    frames: Option<[Handle<StandardMaterial>; POSES]>,
    model: Option<(Handle<Scene>, Handle<AnimationGraph>, AnimationNodeIndex)>,
}

fn load_traveler(mut commands: Commands, assets: Res<AssetServer>) {
    if use_procedural_traveler() {
        commands.init_resource::<Cast>();
        return;
    }
    commands.insert_resource(Cast(
        [
            "characters/traveler.glb",
            "characters/sable.glb",
            "characters/tern.glb",
            "characters/bram.glb",
            "characters/mira.glb",
        ]
        .map(|path| TravelerAssets {
            path,
            gltf: Some(assets.load(path)),
            strip: Some(assets.load_with_settings(
                path.replace(".glb", ".png"),
                |settings: &mut bevy::image::ImageLoaderSettings| {
                    settings.sampler = bevy::image::ImageSampler::nearest();
                },
            )),
            ..default()
        }),
    ));
}

#[cfg(not(target_arch = "wasm32"))]
fn use_procedural_traveler() -> bool {
    std::env::var_os("QNB_PROCEDURAL_TRAVELER").is_some()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/web/session.js")]
extern "C" {
    #[wasm_bindgen(js_name = useProceduralTraveler)]
    fn use_procedural_traveler() -> bool;
}

fn prepare_traveler(
    assets: Res<AssetServer>,
    images: Res<Assets<Image>>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut cast: ResMut<Cast>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    for traveler in &mut cast.0 {
        if traveler.frames.is_none()
            && let Some(strip) = &traveler.strip
            && let Some(image) = images.get(strip)
            && image.width() == 216
            && image.height() == 22
        {
            traveler.frames = Some(std::array::from_fn(|frame| {
                // Map the card to pixel centers to keep adjacent cells out of the sample.
                materials.add(StandardMaterial {
                    base_color_texture: Some(strip.clone()),
                    uv_transform: Affine2::from_scale_angle_translation(
                        Vec2::new(17. / 216., 21. / 22.),
                        0.,
                        Vec2::new((18. * frame as f32 + 0.5) / 216., 0.5 / 22.),
                    ),
                    alpha_mode: AlphaMode::Mask(0.45),
                    unlit: true,
                    cull_mode: None,
                    ..default()
                })
            }));
        }
        if traveler.model.is_none()
            && let Some(handle) = &traveler.gltf
            && matches!(
                assets.recursive_dependency_load_state(handle),
                bevy::asset::RecursiveDependencyLoadState::Loaded
            )
            && let Some(gltf) = gltfs.get(handle)
            && let Some(clip) = gltf.animations.first()
            && clips
                .get(clip)
                .is_some_and(|clip| clip.duration() >= 1.1 - f32::EPSILON)
            && !gltf.scenes.is_empty()
        {
            let (graph, node) = AnimationGraph::from_clip(clip.clone());
            traveler.model = Some((
                assets.load(GltfAssetLabel::Scene(0).from_asset(traveler.path)),
                graphs.add(graph),
                node,
            ));
        }
    }
}

#[derive(Default)]
struct PoseClock {
    walking: bool,
    elapsed: f32,
}

impl PoseClock {
    fn advance(&mut self, delta: f32, walking: bool) {
        if self.walking != walking {
            self.walking = walking;
            self.elapsed = 0.;
        } else {
            let count = if walking { 7. } else { 5. };
            self.elapsed = (self.elapsed + delta) % (count / FPS);
        }
    }

    fn sample(&self) -> (usize, f32) {
        let (first, last) = if self.walking { (5, 11) } else { (0, 4) };
        let pose = (first as f32 + self.elapsed * FPS).min(last as f32);
        (pose as usize, pose / FPS)
    }
}

#[derive(Component)]
pub struct Traveler {
    pub role: Role,
    pub card: Entity,
    pub fallback: Option<Entity>,
    pub walking: bool,
    pub ready: bool,
    pub left: bool,
    pub yaw: f32,
    model: Option<Entity>,
    clock: PoseClock,
}

impl Traveler {
    pub fn new(card: Entity, fallback: Option<Entity>) -> Self {
        Self {
            role: Role::Rook,
            card,
            fallback,
            walking: false,
            ready: false,
            left: false,
            yaw: 0.,
            model: None,
            clock: default(),
        }
    }
}

#[derive(Component)]
struct ModelInstance {
    players: Vec<Entity>,
}

fn attach_models(
    mut commands: Commands,
    cast: Res<Cast>,
    mut travelers: Query<(Entity, &mut Traveler)>,
) {
    for (root, mut traveler) in &mut travelers {
        let Some((scene, _, _)) = &cast.0[traveler.role as usize].model else {
            continue;
        };
        if traveler.model.is_none() {
            let model = commands
                .spawn((
                    traveler.role,
                    ChildOf(root),
                    SceneRoot(scene.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .observe(start_model)
                .id();
            traveler.model = Some(model);
        }
    }
}

fn start_model(
    event: On<SceneInstanceReady>,
    mut commands: Commands,
    cast: Res<Cast>,
    roles: Query<&Role>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
) {
    let Ok(role) = roles.get(event.entity) else {
        return;
    };
    let Some((_, graph, _)) = &cast.0[*role as usize].model else {
        return;
    };
    let mut initialized = Vec::new();
    for entity in children.iter_descendants(event.entity) {
        if players.contains(entity) {
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(graph.clone()));
            initialized.push(entity);
        }
    }
    if !initialized.is_empty() {
        commands.entity(event.entity).insert(ModelInstance {
            players: initialized,
        });
    }
}

fn smoothstep(value: f32) -> f32 {
    let t = value.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn render_travelers(
    time: Res<Time>,
    rig: Res<PlayerRig>,
    combat: Res<crate::combat::state::CombatState>,
    cast: Res<Cast>,
    procedural: Res<PixelArtAssets>,
    mut travelers: Query<&mut Traveler>,
    instances: Query<&ModelInstance>,
    mut transforms: Query<(&mut Transform, &mut Visibility)>,
    mut cards: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let blend = smoothstep((rig.dive_t - 0.53) / 0.22);
    for mut traveler in &mut travelers {
        let assets = &cast.0[traveler.role as usize];
        let resident = traveler.role != Role::Rook;
        if resident && assets.frames.is_none() {
            continue;
        }
        let companion = resident || traveler.fallback.is_some();
        let walking = traveler.walking;
        traveler.clock.advance(time.delta_secs(), walking);
        let (mut frame, mut seek) = traveler.clock.sample();
        if !companion && rig.jump_offset > 0.15 {
            frame = 6;
            seek = 0.6;
        }
        let instance = traveler.model.and_then(|entity| {
            instances
                .get(entity)
                .ok()
                .map(|instance| (entity, instance))
        });
        let loaded_card = assets.frames.is_some();
        traveler.ready = loaded_card && (rig.dive_t < 0.7 || instance.is_some());
        let card_weight = if instance.is_none() && !loaded_card {
            if companion {
                f32::from(rig.dive_t < 0.64)
            } else {
                1. - smoothstep((rig.dive_t - 0.56) / 0.15)
            }
        } else {
            1. - smoothstep((rig.dive_t - 0.61) / 0.14)
        };
        let card_size = if loaded_card {
            CARD_SIZE
        } else {
            Vec3::new(2.2, 2.75, 1.0)
        };
        if let Ok((mut transform, mut visibility)) = transforms.get_mut(traveler.card) {
            *visibility = visible(card_weight);
            *transform =
                crate::camera::hero_card(Vec3::ZERO, traveler.left, card_size * card_weight);
            if !companion {
                let sign = if traveler.left { 1. } else { -1. };
                if let crate::combat::state::Motion::Roll { elapsed, .. } = combat.motion {
                    let tuck = combat.motion.tuck();
                    transform
                        .rotate_local_z(sign * std::f32::consts::TAU * smoothstep(elapsed / 0.46));
                    transform.scale.y *= 1. - 0.42 * tuck;
                    transform.translation *= 1. - 0.30 * tuck;
                } else {
                    let (swing, heavy) = combat.motion.swing();
                    transform.rotate_local_z(sign * swing * if heavy { 0.58 } else { 0.32 });
                }
            }
        }
        if let Ok(mut material) = cards.get_mut(traveler.card) {
            material.0 = if let Some(frames) = &assets.frames {
                frames[frame].clone()
            } else if companion {
                procedural.companion_frames[frame].clone()
            } else {
                procedural.hero_frames[frame].clone()
            };
        }
        let model_weight = if companion {
            blend
        } else {
            // The camera enters the local body's space. Hand off to the first-person viewmodel.
            blend * (1. - smoothstep((rig.dive_t - 0.70) / 0.14))
        };
        if let Some((entity, instance)) = instance {
            if let Ok((mut transform, mut visibility)) = transforms.get_mut(entity) {
                *visibility = visible(model_weight);
                *transform = Transform::from_rotation(Quat::from_rotation_y(traveler.yaw))
                    .with_scale(Vec3::splat(model_weight));
            }
            if let Some((_, _, node)) = &assets.model {
                for &entity in &instance.players {
                    if let Ok(mut player) = players.get_mut(entity) {
                        if model_weight > 0.02 {
                            player.play(*node).pause().set_seek_time(seek);
                        } else {
                            player.stop(*node);
                        }
                    }
                }
            }
        }
        if let Some(fallback) = traveler.fallback
            && let Ok((mut transform, mut visibility)) = transforms.get_mut(fallback)
        {
            *visibility = visible(if instance.is_none() {
                1. - card_weight
            } else {
                0.
            });
            transform.rotation = Quat::from_rotation_y(traveler.yaw);
            transform.scale = Vec3::splat(1. - card_weight);
        }
    }
}

fn visible(weight: f32) -> Visibility {
    if weight > 0.02 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_and_walk_wrap_independently_and_share_pose_timing() {
        let mut clock = PoseClock::default();
        clock.advance(0.49, false);
        assert_eq!(clock.sample(), (4, 0.4));
        clock.advance(0.02, false);
        assert_eq!(clock.sample().0, 0);
        clock.advance(0.2, true);
        assert_eq!(clock.sample(), (5, 0.5));
        clock.advance(0.65, true);
        assert_eq!(clock.sample(), (11, 1.1));
        clock.advance(0.06, true);
        assert_eq!(clock.sample().0, 5);
        clock.advance(0.016, false);
        assert_eq!(clock.sample(), (0, 0.));
    }
}
