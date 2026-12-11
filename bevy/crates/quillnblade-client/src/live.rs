#[cfg(not(target_arch = "wasm32"))]
use std::io::{self, BufRead, BufReader, Read, Write};
#[cfg(not(target_arch = "wasm32"))]
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use quillnblade_core::PlayerState;
use serde_json::{Value, json};

use crate::camera::PlayerRig;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(module = "/web/session.js")]
extern "C" {
    #[wasm_bindgen(js_name = playerName)]
    fn player_name() -> String;
    #[wasm_bindgen(js_name = playerSession)]
    fn player_session() -> String;
    #[wasm_bindgen(catch, js_name = sendGameRequest)]
    async fn send_game_request(body: String, timeout_ms: u32) -> Result<JsValue, JsValue>;
    async fn delay(ms: u32);
}

#[cfg(not(target_arch = "wasm32"))]
fn spawn_network(task: impl Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || bevy::tasks::block_on(task));
}

#[cfg(target_arch = "wasm32")]
fn spawn_network(task: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(task);
}

async fn wait_for_poll() {
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::sleep(Duration::from_millis(100));
    #[cfg(target_arch = "wasm32")]
    delay(100).await;
}

pub struct LivePlugin;

#[derive(Resource, Default)]
pub(crate) struct Feedback {
    pub open: bool,
    draft: String,
    status: String,
    pending: bool,
}

#[derive(Component)]
struct Panel;
#[derive(Component)]
struct Draft;
#[derive(Component)]
struct Status;
#[derive(Component)]
struct Submit;
#[derive(Component)]
struct Peer {
    id: u32,
    target: Vec3,
    yaw: f32,
    left: bool,
    walking_until: f64,
    clip: crate::camera::HeroClip,
    card: Entity,
    model: Entity,
}
#[derive(Component)]
struct CompanionCard;
#[derive(Component)]
struct CompanionModel;

#[derive(Clone)]
struct Host {
    #[cfg(not(target_arch = "wasm32"))]
    address: SocketAddr,
    name: String,
    session: String,
}

impl Host {
    #[cfg(not(target_arch = "wasm32"))]
    fn load() -> Option<Self> {
        let address = std::env::var("QNB_SERVER").ok()?;
        Some(Self {
            address: address
                .parse()
                .expect("QNB_SERVER must be an IP address and port"),
            name: std::env::var("QNB_PLAYER").expect("set QNB_PLAYER to a display name"),
            session: std::env::var("QNB_SESSION")
                .expect("set QNB_SESSION to a private random session ID"),
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn load() -> Option<Self> {
        Some(Self {
            name: player_name(),
            session: player_session(),
        })
    }

    async fn request(&self, kind: &str, mut data: Value) -> Result<Value, String> {
        data["kind"] = json!(kind);
        data["version"] = json!(1);
        data["session"] = json!(self.session);
        data["name"] = json!(self.name);
        let timeout = if kind == "feedback" { 8000 } else { 1000 };
        let response = self.exchange(&data, timeout).await.map_err(|_| {
            if kind == "feedback" {
                "No response from host. Check GitHub before retrying.".to_owned()
            } else {
                "Reconnecting to host".to_owned()
            }
        })?;
        match response["error"].as_str() {
            Some(error) => Err(error.to_owned()),
            None => Ok(response),
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn exchange(&self, data: &Value, timeout_ms: u32) -> io::Result<Value> {
        let timeout = Duration::from_millis(600);
        let mut stream = TcpStream::connect_timeout(&self.address, timeout)?;
        stream.set_write_timeout(Some(timeout))?;
        stream.set_read_timeout(Some(Duration::from_millis(u64::from(timeout_ms))))?;
        serde_json::to_writer(&mut stream, data)?;
        stream.write_all(b"\n")?;
        let mut response = String::new();
        BufReader::new(stream)
            .take(65536)
            .read_line(&mut response)?;
        Ok(serde_json::from_str(&response)?)
    }

    #[cfg(target_arch = "wasm32")]
    async fn exchange(&self, data: &Value, timeout_ms: u32) -> Result<Value, ()> {
        let response = send_game_request(data.to_string(), timeout_ms)
            .await
            .map_err(|_| ())?;
        let text = response.as_string().ok_or(())?;
        serde_json::from_str(&text).map_err(|_| ())
    }
}

enum NetworkEvent {
    Restore(PlayerState),
    Peers(Vec<PlayerState>),
    Disconnected,
}

#[derive(Resource)]
struct Connection {
    host: Host,
    position: Arc<Mutex<Option<PlayerState>>>,
    events: Mutex<mpsc::Receiver<NetworkEvent>>,
    feedback_tx: mpsc::Sender<Result<Value, String>>,
    feedback_rx: Mutex<mpsc::Receiver<Result<Value, String>>>,
}

impl Connection {
    fn start(host: Host) -> Self {
        let position = Arc::new(Mutex::new(None::<PlayerState>));
        let worker_position = position.clone();
        let worker_host = host.clone();
        let (tx, events) = mpsc::sync_channel(2);
        spawn_network(async move {
            let mut joined = false;
            loop {
                if !joined {
                    if let Ok(reply) = worker_host.request("join", json!({})).await {
                        if let Ok(player) = serde_json::from_value(reply["player"].clone()) {
                            if tx.send(NetworkEvent::Restore(player)).is_err() {
                                break;
                            }
                        }
                        joined = true;
                    }
                } else {
                    let player = worker_position.lock().unwrap().clone();
                    if let Some(player) = player {
                        if let Ok(reply) = worker_host.request("update", json!(player)).await {
                            if let Ok(peers) = serde_json::from_value(reply["peers"].clone()) {
                                if matches!(
                                    tx.try_send(NetworkEvent::Peers(peers)),
                                    Err(mpsc::TrySendError::Disconnected(_))
                                ) {
                                    break;
                                }
                            }
                        } else if matches!(
                            tx.try_send(NetworkEvent::Disconnected),
                            Err(mpsc::TrySendError::Disconnected(_))
                        ) {
                            break;
                        }
                    }
                }
                wait_for_poll().await;
            }
        });
        let (feedback_tx, feedback_rx) = mpsc::channel();
        Self {
            host,
            position,
            events: Mutex::new(events),
            feedback_tx,
            feedback_rx: Mutex::new(feedback_rx),
        }
    }
}

impl Plugin for LivePlugin {
    fn build(&self, app: &mut App) {
        if let Some(host) = Host::load() {
            app.insert_resource(Connection::start(host));
        }
        app.init_resource::<Feedback>()
            .add_systems(Startup, setup)
            .add_systems(PreUpdate, feedback_input.after(bevy::input::InputSystems))
            .add_systems(Update, ((sync_players, animate_peers).chain(), feedback_ui));
    }
}

fn setup(mut commands: Commands) {
    commands
        .spawn((
            Panel,
            Node {
                position_type: PositionType::Absolute,
                top: px(25),
                left: px(25),
                width: percent(65),
                max_width: px(640),
                max_height: percent(85),
                overflow: Overflow::clip(),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
            GlobalZIndex(100),
            BackgroundColor(Color::srgb(0.09, 0.11, 0.16)),
            Visibility::Hidden,
        ))
        .with_children(|panel| {
            panel.spawn(Text::new("Send feedback | F2 to close"));
            panel
                .spawn((
                    Node {
                        min_height: px(100),
                        max_height: px(250),
                        overflow: Overflow::clip(),
                        padding: UiRect::all(px(8)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.16, 0.19, 0.24)),
                ))
                .with_children(|input| {
                    input.spawn((Draft, Text::new("")));
                });
            panel
                .spawn((
                    Button,
                    Submit,
                    Node {
                        padding: UiRect::all(px(8)),
                        align_self: AlignSelf::Start,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.23, 0.29, 0.40)),
                ))
                .with_children(|button| {
                    button.spawn(Text::new("Submit"));
                });
            panel.spawn((Status, Text::new("")));
        });
}

fn feedback_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut events: MessageReader<KeyboardInput>,
    mut feedback: ResMut<Feedback>,
    mut rig: ResMut<PlayerRig>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    if keys.just_pressed(KeyCode::F2) {
        feedback.open = !feedback.open;
        if feedback.open {
            rig.mouse_captured = false;
            if let Ok(mut cursor) = cursor.single_mut() {
                cursor.grab_mode = CursorGrabMode::None;
                cursor.visible = true;
            }
        }
    }
    for event in events.read() {
        if !feedback.open || feedback.pending || event.state != ButtonState::Pressed {
            continue;
        }
        match &event.logical_key {
            Key::Backspace => {
                feedback.draft.pop();
            }
            Key::Enter if feedback.draft.len() < 3000 => feedback.draft.push('\n'),
            _ => {
                if let Some(text) = &event.text {
                    for character in text.chars().filter(|c| !c.is_control()) {
                        if feedback.draft.len() + character.len_utf8() <= 3000 {
                            feedback.draft.push(character);
                        }
                    }
                }
            }
        }
    }
}

fn feedback_ui(
    mut feedback: ResMut<Feedback>,
    connection: Option<Res<Connection>>,
    buttons: Query<&Interaction, (Changed<Interaction>, With<Submit>)>,
    mut panel: Single<&mut Visibility, With<Panel>>,
    mut draft: Single<&mut Text, (With<Draft>, Without<Status>)>,
    mut status: Single<&mut Text, (With<Status>, Without<Draft>)>,
) {
    if let Some(result) = connection
        .as_ref()
        .and_then(|net| net.feedback_rx.lock().unwrap().try_recv().ok())
    {
        feedback.pending = false;
        match result {
            Ok(value) if value["issue"].is_u64() => {
                feedback.status = format!("Created GitHub issue #{}", value["issue"]);
                feedback.draft.clear();
            }
            Ok(_) => feedback.status = "Host returned an unexpected response.".into(),
            Err(error) => feedback.status = error,
        }
    }
    if feedback.open && !feedback.pending && buttons.iter().any(|i| *i == Interaction::Pressed) {
        match connection {
            Some(net) if !feedback.draft.trim().is_empty() => {
                let host = net.host.clone();
                let tx = net.feedback_tx.clone();
                let text = feedback.draft.clone();
                feedback.pending = true;
                feedback.status = "Submitting…".into();
                spawn_network(async move {
                    let _ = tx.send(
                        host.request(
                            "feedback",
                            json!({
                                "text": text,
                                "client_commit": option_env!("QNB_BUILD_COMMIT").unwrap_or("local"),
                            }),
                        )
                        .await,
                    );
                });
            }
            Some(_) => feedback.status = "Enter a report first.".into(),
            None => feedback.status = "Join a host to submit feedback.".into(),
        }
    }
    if feedback.is_changed() {
        **panel = if feedback.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        draft.0.clone_from(&feedback.draft);
        status.0.clone_from(&feedback.status);
    }
}

fn sync_players(
    mut commands: Commands,
    net: Option<Res<Connection>>,
    mut rig: ResMut<PlayerRig>,
    mut markers: Query<(Entity, &mut Peer)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    art: Res<crate::pixel_art::PixelArtAssets>,
    mut last_sync: Local<Option<f64>>,
    time: Res<Time<Real>>,
) {
    let Some(net) = net else { return };
    let mut latest = None;
    for event in net.events.lock().unwrap().try_iter() {
        match event {
            NetworkEvent::Restore(state) => {
                rig.pos = Vec3::from_array(state.position);
                rig.yaw = state.yaw;
                rig.target_scope = state.active_scope;
            }
            NetworkEvent::Peers(peers) => {
                *last_sync = Some(time.elapsed_secs_f64());
                latest = Some(peers);
            }
            NetworkEvent::Disconnected => {
                if last_sync.is_some_and(|last| time.elapsed_secs_f64() - last > 3.0) {
                    latest = Some(Vec::new());
                }
            }
        }
    }
    *net.position.lock().unwrap() = Some(PlayerState::new(
        0,
        rig.pos.to_array(),
        rig.yaw,
        rig.target_scope,
    ));
    let Some(mut peers) = latest else { return };
    for (entity, mut marker) in &mut markers {
        if let Some(index) = peers.iter().position(|p| p.id == marker.id) {
            let peer = peers.swap_remove(index);
            let target = Vec3::from_array(peer.position);
            let delta = target - marker.target;
            if delta.length_squared() > 0.0001 {
                marker.walking_until = time.elapsed_secs_f64() + 0.22;
            }
            if delta.x.abs() > 0.01 {
                marker.left = delta.x < 0.;
            }
            marker.target = target;
            marker.yaw = peer.yaw;
        } else {
            commands.entity(entity).despawn();
        }
    }
    for peer in peers {
        let target = Vec3::from_array(peer.position);
        let card = commands
            .spawn((
                CompanionCard,
                Mesh3d(meshes.add(Rectangle::default())),
                MeshMaterial3d(art.companion_frames[0].clone()),
            ))
            .id();
        let model = spawn_companion(&mut commands, &mut meshes, &mut materials);
        commands
            .spawn((
                Peer {
                    id: peer.id,
                    target,
                    yaw: peer.yaw,
                    left: peer.yaw.sin() > 0.,
                    walking_until: 0.,
                    clip: default(),
                    card,
                    model,
                },
                Transform::from_translation(target),
                Visibility::Inherited,
            ))
            .add_children(&[card, model]);
    }
}

fn spawn_companion(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    use crate::pixel_art::{OCHRE, TEAL, TUNIC};
    let cube = meshes.add(Cuboid::default());
    let [cloth, ink, scarf] =
        [OCHRE, TUNIC, TEAL].map(|[r, g, b, _]| materials.add(Color::srgb_u8(r, g, b)));
    commands
        .spawn((CompanionModel, Transform::default(), Visibility::Hidden))
        .with_children(|root| {
            for (size, offset, mat) in [
                ([0.22, 0.68, 0.30], [-0.16, 0.34, 0.], &ink),
                ([0.22, 0.68, 0.30], [0.16, 0.34, 0.], &ink),
                ([0.65, 0.84, 0.44], [0., 0.99, 0.], &ink),
                ([0.78, 0.94, 0.22], [0., 1., 0.27], &cloth),
                ([0.78, 0.18, 0.63], [0., 1.40, 0.], &scarf),
                ([0.64, 0.52, 0.62], [0., 1.74, 0.], &cloth),
                ([0.50, 0.12, 0.51], [0., 2.04, 0.], &cloth),
                ([0.68, 0.09, 0.22], [0., 1.93, -0.29], &cloth),
                ([0.43, 0.36, 0.08], [0., 1.73, -0.31], &ink),
                ([0.40, 0.27, 0.27], [0., 1.84, 0.38], &cloth),
            ] {
                root.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_translation(offset.into()).with_scale(size.into()),
                ));
            }
        })
        .id()
}

fn animate_peers(
    time: Res<Time<Real>>,
    rig: Res<PlayerRig>,
    art: Res<crate::pixel_art::PixelArtAssets>,
    mut peers: Query<(&mut Peer, &mut Transform)>,
    mut cards: Query<
        (
            &mut Transform,
            &mut Visibility,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        (With<CompanionCard>, Without<Peer>),
    >,
    mut models: Query<
        (&mut Transform, &mut Visibility),
        (With<CompanionModel>, Without<Peer>, Without<CompanionCard>),
    >,
) {
    for (mut peer, mut root) in &mut peers {
        root.translation = root
            .translation
            .lerp(peer.target, 1. - (-22. * time.delta_secs()).exp());
        let walking = time.elapsed_secs_f64() < peer.walking_until;
        let frame = peer.clip.frame(time.delta_secs(), walking);
        let flat = rig.dive_t < 0.64;
        if let Ok((mut tf, mut vis, mut mat)) = cards.get_mut(peer.card) {
            *vis = if flat {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            *tf = crate::camera::hero_card(Vec3::ZERO, peer.left, Vec3::new(2.2, 2.75, 1.));
            mat.0 = art.companion_frames[frame].clone();
        }
        if let Ok((mut tf, mut vis)) = models.get_mut(peer.model) {
            *vis = if flat {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
            tf.rotation = Quat::from_rotation_y(peer.yaw);
        }
    }
}
