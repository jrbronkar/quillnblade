//! Oakhaven residents are local scenery. Their errands and stories need no relay state.
use crate::{
    camera::{MainWorldCamera, PlayerRig, ValleyWorldRes, update_camera_dive_and_atmosphere},
    live::Feedback,
    pixel_art::PixelArtAssets,
    traveler::{Role, Traveler},
};
use bevy::prelude::*;
use quillnblade_core::ValleyWorld;

pub struct VillagePlugin;
impl Plugin for VillagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Conversation>()
            .add_systems(Startup, speech_bubble)
            .add_systems(
                Update,
                (errands, speak)
                    .chain()
                    .after(update_camera_dive_and_atmosphere),
            );
    }
}

struct Neighbor {
    role: Option<Role>,
    name: &'static str,
    job: &'static str,
    start: Vec2,
    end: Vec2,
    pause: f32,
    call: [&'static str; 2],
    lines: [&'static str; 3],
    again: &'static str,
}

// Coordinates are relative to the well. Keep the center lane and inn door open.
const NEIGHBORS: [Neighbor; 5] = [
    Neighbor {
        role: Some(Role::Bram),
        name: "Bram",
        job: "Baker",
        start: Vec2::new(-5.95, 5.8),
        end: Vec2::new(-8.8, 2.8),
        pause: 5.,
        call: ["Bread's out! Mind the crust.", "One loaf short. Again."],
        lines: [
            "I bake twelve loaves. I sell eleven. Every dawn the last one goes missing.",
            "This morning I caught Tern slipping it into her satchel.",
            "Ask her who it's for. If someone's hungry, I'll bake thirteen.",
        ],
        again: "Still warm. Here, take the heel for the road.",
    },
    Neighbor {
        role: Some(Role::Tern),
        name: "Tern",
        job: "Courier",
        start: Vec2::new(-9.1, -1.85),
        end: Vec2::new(-3.7, -1.1),
        pause: 8.,
        call: ["Post for the north road!", "Where did I put that seal?"],
        lines: [
            "A letter came up in the well bucket. Dry as a bone.",
            "It said, 'Please leave bread for two.' No names. Just a little sun drawn in wax.",
            "I lower a loaf before dawn. The rope always comes back lighter.",
        ],
        again: "If you see Bram, tell him the loaf made it.",
    },
    Neighbor {
        role: Some(Role::Sable),
        name: "Sable",
        job: "Watchkeeper",
        start: Vec2::new(2.52, 0.45),
        end: Vec2::new(3.4, -4.),
        pause: 10.,
        call: ["Quiet. Listen to the rope.", "All clear by the gate."],
        lines: [
            "I guard a well. Laugh if you like. I used to guard a door.",
            "Stand back and look down. See the gaps in that ring of stones?",
            "Now look under the roof at eye level. That's where the door used to be.",
        ],
        again: "The rope creaks twice when the wind dies. I only pull it once.",
    },
    Neighbor {
        role: Some(Role::Mira),
        name: "Mira",
        job: "Herbalist",
        start: Vec2::new(5.6, 6.),
        end: Vec2::new(9.1, 2.),
        pause: 3.5,
        call: ["Mint for the journey?", "Best picked by lamplight."],
        lines: [
            "Smell that? River mint. There hasn't been a river here in eighty years.",
            "It only grows beside the lamps. I carried a cutting home and it went grey.",
            "Sable says the old river runs under the well. I think it still sees the stars.",
        ],
        again: "Rub a leaf between your fingers. The scent stays till morning.",
    },
    Neighbor {
        role: None,
        name: "Nell",
        job: "Innkeeper",
        start: Vec2::new(-10.4, -10.05),
        end: Vec2::new(-10.4, -10.05),
        pause: 0.,
        call: ["Mind the last stair.", "Come in by the fire."],
        lines: [
            "Two beds upstairs. Take the green quilt if you sleep light.",
            "The red one faces the church. Every night the bell rings once, just before dawn.",
            "I took the rope down last winter. Still rings.",
        ],
        again: "Stairs on your left as you come in. Leave the lamp burning.",
    },
];

#[derive(Component)]
struct Resident {
    index: usize,
    elapsed: f32,
    returning: bool,
}

pub fn spawn_residents(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    art: &PixelArtAssets,
    world: &ValleyWorld,
) {
    let card_mesh = meshes.add(Rectangle::default());
    let shadow = meshes.add(Rectangle::new(1.35, 0.76));
    for (index, n) in NEIGHBORS.iter().enumerate() {
        let Some(role) = n.role else {
            // Nell stays behind the counter. Her model belongs to the taproom layer.
            commands.spawn((
                Resident {
                    index,
                    elapsed: 0.,
                    returning: false,
                },
                Transform::from_translation(ground(world, n.start)),
            ));
            continue;
        };
        let card = commands
            .spawn((
                Mesh3d(card_mesh.clone()),
                MeshMaterial3d(art.hero_frames[0].clone()),
                Visibility::Hidden,
            ))
            .id();
        let mut actor = Traveler::new(card, None);
        actor.role = role;
        actor.left = n.start.x > 0.;
        actor.yaw = if actor.left { 2.45 } else { -2.45 };
        commands
            .spawn((
                actor,
                Resident {
                    index,
                    elapsed: 0.,
                    returning: false,
                },
                Transform::from_translation(ground(world, n.start)),
                Visibility::Inherited,
            ))
            .add_child(card)
            .with_children(|p| {
                p.spawn((
                    Mesh3d(shadow.clone()),
                    MeshMaterial3d(art.hero_shadow.clone()),
                    Transform::from_xyz(0., 0.068, 0.)
                        .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
                ));
            });
    }
}

fn ground(world: &ValleyWorld, offset: Vec2) -> Vec3 {
    let x = world.town_center[0] + offset.x;
    let z = world.town_center[1] - 1. + offset.y;
    Vec3::new(x, ValleyWorld::terrain_height(x, z, world.seed), z)
}

const TERN: usize = 1;
const REACH: f32 = 3.9;
fn errands(
    time: Res<Time>,
    world: Res<ValleyWorldRes>,
    rig: Res<PlayerRig>,
    chat: Res<Conversation>,
    mut people: Query<(&mut Resident, &mut Transform, &mut Traveler)>,
) {
    for (mut r, mut tf, mut actor) in &mut people {
        let n = &NEIGHBORS[r.index];
        let to_player = rig.pos.xz() - tf.translation.xz();
        let nearby = to_player.length() < REACH || chat.active == Some(r.index);
        let (from, to) = if r.returning {
            (n.end, n.start)
        } else {
            (n.start, n.end)
        };
        let mut facing = to_player;
        actor.walking = false;
        if !nearby {
            r.elapsed += time.delta_secs();
            let t = ((r.elapsed - n.pause) * 1.28 / from.distance(to)).clamp(0., 1.);
            tf.translation = ground(&world.0, from.lerp(to, t));
            if t > 0. {
                actor.walking = t < 1.;
                facing = to - from;
            } else {
                facing = Vec2::new(-from.x, 3.);
            }
            if t >= 1. {
                r.elapsed = 0.;
                r.returning = !r.returning;
            }
        }
        if facing.length_squared() > 0.01 {
            actor.yaw = (-facing.x).atan2(-facing.y);
            actor.left = facing.x < 0.;
        }
    }
}

#[derive(Resource, Default)]
struct Conversation {
    active: Option<usize>,
    page: usize,
    heard: [bool; NEIGHBORS.len()],
    reported: bool,
    quiet_until: f32,
}

impl Conversation {
    fn delivery(&self, index: usize) -> bool {
        matches!(NEIGHBORS[index].role, Some(Role::Bram)) && self.heard[TERN]
    }

    fn last(&self, index: usize) -> bool {
        self.heard[index] || self.page + 1 == NEIGHBORS[index].lines.len() || self.delivery(index)
    }

    fn advance(&mut self, index: usize, now: f32) {
        if self.active != Some(index) {
            self.active = Some(index);
            self.page = 0;
        } else if self.last(index) {
            if self.delivery(index) {
                self.reported = true;
            }
            self.heard[index] = true;
            self.active = None;
            self.quiet_until = now + 2.;
        } else {
            self.page += 1;
        }
    }

    fn line(&self, index: usize) -> &'static str {
        if self.delivery(index) {
            if self.reported {
                "Thirteen loaves today. Two little ones for the bucket."
            } else {
                "Two, you say? Tomorrow I'll bake a pair of little rolls. They fit the pail better."
            }
        } else if self.heard[index] {
            NEIGHBORS[index].again
        } else {
            NEIGHBORS[index].lines[self.page]
        }
    }
}

#[derive(Component)]
struct Bubble;
#[derive(Component)]
struct Tail;
#[derive(Component)]
enum CopyLine {
    Heading,
    Body,
    Hint,
}

fn speech_bubble(mut commands: Commands) {
    let paper = Color::srgb_u8(250, 232, 193);
    commands
        .spawn((
            Bubble,
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(16), px(10)),
                border: UiRect::all(px(2)),
                row_gap: px(4),
                ..default()
            },
            GlobalZIndex(20),
            BackgroundColor(paper),
            BorderColor::all(Color::srgb_u8(77, 48, 45)),
            BorderRadius::all(px(14)),
            Visibility::Hidden,
        ))
        .with_children(|b| {
            for (kind, size, color) in [
                (CopyLine::Heading, 15., (129, 55, 36)),
                (CopyLine::Body, 19., (39, 30, 43)),
                (CopyLine::Hint, 14., (27, 87, 82)),
            ] {
                b.spawn((
                    kind,
                    Text::new(""),
                    TextFont {
                        font_size: size,
                        ..default()
                    },
                    TextColor(Color::srgb_u8(color.0, color.1, color.2)),
                ));
            }
            b.spawn((
                Tail,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(14),
                    height: px(14),
                    bottom: px(-7),
                    ..default()
                },
                UiTransform::from_rotation(Rot2::degrees(45.)),
                BackgroundColor(paper),
            ));
        });
}

// Prevent a prompt or an overheard remark from reaching across the well basin.
fn crosses_well(player: Vec2, person: Vec2, well: Vec2) -> bool {
    let ray = person - player;
    let t = ((well - player).dot(ray) / ray.length_squared().max(0.001)).clamp(0., 1.);
    (player + t * ray).distance_squared(well) < 1.35 * 1.35
}

fn speak(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    feedback: Res<Feedback>,
    rig: Res<PlayerRig>,
    mut chat: ResMut<Conversation>,
    world: Res<ValleyWorldRes>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<MainWorldCamera>>,
    residents: Query<(&Resident, &Transform, Option<&Traveler>)>,
    bubble: Single<(&mut Node, &mut Visibility), With<Bubble>>,
    mut tail: Single<&mut Node, (With<Tail>, Without<Bubble>)>,
    mut text: Query<(&CopyLine, &mut Text, &mut Node), (Without<Tail>, Without<Bubble>)>,
) {
    let (mut node, mut visible) = bubble.into_inner();
    *visible = Visibility::Hidden;
    let now = time.elapsed_secs();
    if feedback.open || keys.just_pressed(KeyCode::Escape) {
        chat.active = None;
        chat.quiet_until = now + 1.;
        return;
    }
    let (cam, pose) = *camera;
    let view = GlobalTransform::from(*pose);
    let size = window.size();
    let well = Vec2::from_array(world.0.town_center) - Vec2::Y;
    let mut targets = Vec::new();
    let room = crate::interiors::room(&world.0, rig.pos);
    for (r, tf, person) in &residents {
        if room != crate::interiors::room(&world.0, tf.translation) {
            continue;
        }
        let distance = rig.pos.xz().distance(tf.translation.xz());
        if distance > 10.
            || person.is_some_and(|p| !p.ready)
            || crosses_well(rig.pos.xz(), tf.translation.xz(), well)
        {
            continue;
        }
        let project = |y| cam.world_to_ndc(&view, tf.translation + Vec3::Y * y);
        let Some(center) = project(1.37) else {
            continue;
        };
        if center.z <= 0. || center.x.abs() > 1. || center.y.abs() > 1. {
            continue;
        }
        let head = project(2.95 - 0.88 * rig.eased_dive()).unwrap_or(center);
        let anchor = (Vec2::ONE + head.xy() * Vec2::new(1., -1.)) * size * 0.5;
        targets.push((r.index, distance, anchor, person.is_some_and(|p| p.walking)));
    }
    targets.sort_by(|a, b| a.1.total_cmp(&b.1));
    let selected = if let Some(id) = chat.active {
        targets.iter().find(|t| t.0 == id && t.1 < REACH + 1.)
    } else {
        targets.first()
    };
    let Some(&(id, distance, anchor, walking)) = selected else {
        chat.active = None;
        return;
    };
    let nearby = distance <= REACH;
    if keys.just_pressed(KeyCode::KeyF) && (nearby || chat.active.is_some()) {
        chat.advance(id, now);
    }
    let n = &NEIGHBORS[id];
    let slot = (now / 6.) as usize;
    let (heading, body, hint, width) = if chat.active.is_some() {
        let last = chat.last(id);
        (
            format!("{}  /  {}", n.name, n.job),
            chat.line(id),
            if last {
                "F   Finish     Esc   Leave"
            } else {
                "F   Next     Esc   Leave"
            },
            348.,
        )
    } else if now < chat.quiet_until {
        return;
    } else if nearby {
        (format!("{}   [F] Talk", n.name), "", "", 174.)
    } else if !walking && now % 6. < 3.2 {
        (n.name.to_string(), n.call[slot % 2], "", 265.)
    } else {
        return;
    };
    let width = f32::min(width, (size.x - 20.).max(1.));
    let x = (anchor.x - width * 0.5).clamp(8., (size.x - width - 8.).max(8.));
    node.width = px(width);
    node.left = px(x);
    // Anchor the bottom edge so reflow and longer lines grow away from the speaker.
    let room: f32 = if hint.is_empty() { 100. } else { 210. };
    let base = anchor.y.clamp(room.min(size.y - 10.), size.y - 10.);
    node.bottom = px(size.y - base + 12.);
    tail.left = px((anchor.x - x).clamp(19., (width - 19.).max(19.)) - 9.);
    *visible = Visibility::Visible;
    for (kind, mut label, mut field) in &mut text {
        let value = match kind {
            CopyLine::Heading => heading.as_str(),
            CopyLine::Body => body,
            CopyLine::Hint => hint,
        };
        if label.0 != value {
            label.0 = value.to_owned();
        }
        field.display = if value.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn well_blocks_only_crossing_paths() {
        assert!(crosses_well(Vec2::X * 2., Vec2::NEG_X * 2., Vec2::ZERO));
        assert!(!crosses_well(Vec2::X * 2., Vec2::X * 4., Vec2::ZERO));
        assert!(!crosses_well(Vec2::X * 2., Vec2::X * 2., Vec2::ZERO));
    }
    #[test]
    fn hearing_tern_first_unlocks_the_delivery_once() {
        let mut chat = Conversation::default();
        for _ in 0..4 {
            chat.advance(TERN, 0.);
        }
        chat.advance(0, 0.);
        assert!(chat.last(0));
        chat.advance(0, 0.);
        assert!(chat.active.is_none() && chat.reported);
    }
    #[test]
    fn bread_story_changes_on_return() {
        let mut chat = Conversation::default();
        for id in [0, 1] {
            for _ in 0..4 {
                chat.advance(id, 0.);
            }
            assert_eq!(chat.active, None);
            assert!(chat.heard[id]);
        }
        chat.advance(0, 0.);
        assert!(chat.line(0).contains("rolls"));
        chat.advance(0, 0.);
        assert!(chat.line(0).contains("Thirteen"));
    }
}
