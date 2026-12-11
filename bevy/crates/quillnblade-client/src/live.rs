use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use quillnblade_core::PlayerState;
use serde_json::{Value, json};

use crate::camera::PlayerRig;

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
struct Peer(u32);

#[derive(Clone)]
struct Host {
    address: SocketAddr,
    name: String,
    session: String,
}

impl Host {
    fn request(&self, kind: &str, mut data: Value) -> Result<Value, String> {
        data["kind"] = json!(kind);
        data["version"] = json!(1);
        data["session"] = json!(self.session);
        data["name"] = json!(self.name);
        let exchange = || -> io::Result<Value> {
            let timeout = Duration::from_millis(600);
            let mut stream = TcpStream::connect_timeout(&self.address, timeout)?;
            stream.set_write_timeout(Some(timeout))?;
            stream.set_read_timeout(Some(if kind == "feedback" {
                Duration::from_secs(8)
            } else {
                timeout
            }))?;
            serde_json::to_writer(&mut stream, &data)?;
            stream.write_all(b"\n")?;
            let mut response = String::new();
            BufReader::new(stream)
                .take(65536)
                .read_line(&mut response)?;
            Ok(serde_json::from_str(&response)?)
        };
        let response = exchange().map_err(|_| {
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
        std::thread::spawn(move || {
            let mut joined = false;
            loop {
                if !joined {
                    if let Ok(reply) = worker_host.request("join", json!({})) {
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
                        if let Ok(reply) = worker_host.request("update", json!(player)) {
                            if let Ok(peers) = serde_json::from_value(reply["peers"].clone()) {
                                if tx.send(NetworkEvent::Peers(peers)).is_err() {
                                    break;
                                }
                            }
                        } else if tx.send(NetworkEvent::Disconnected).is_err() {
                            break;
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(100));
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
        if let Ok(address) = std::env::var("QNB_SERVER") {
            let host = Host {
                address: address
                    .parse()
                    .expect("QNB_SERVER must be an IP address and port"),
                name: std::env::var("QNB_PLAYER").expect("set QNB_PLAYER to a display name"),
                session: std::env::var("QNB_SESSION")
                    .expect("set QNB_SESSION to a private random session ID"),
            };
            app.insert_resource(Connection::start(host));
        }
        app.init_resource::<Feedback>()
            .add_systems(Startup, setup)
            .add_systems(PreUpdate, feedback_input.after(bevy::input::InputSystems))
            .add_systems(Update, (sync_players, feedback_ui));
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
            panel.spawn(Text::new("Send feedback · F2 to close"));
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
                std::thread::spawn(move || {
                    let _ = tx.send(host.request(
                        "feedback",
                        json!({
                            "text": text,
                            "client_commit": option_env!("QNB_BUILD_COMMIT").unwrap_or("local"),
                        }),
                    ));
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
    mut markers: Query<(Entity, &Peer, &mut Transform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut appearance: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    mut last_sync: Local<Option<std::time::Instant>>,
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
                *last_sync = Some(std::time::Instant::now());
                latest = Some(peers);
            }
            NetworkEvent::Disconnected => {
                if last_sync.is_some_and(|last| last.elapsed() > Duration::from_secs(3)) {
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
    let (mesh, material) = appearance.get_or_insert_with(|| {
        (
            meshes.add(Capsule3d::new(0.38, 0.85)),
            materials.add(Color::srgb(0.35, 0.75, 0.85)),
        )
    });
    let transform = |peer: &PlayerState| {
        Transform::from_translation(Vec3::from_array(peer.position) + Vec3::Y * 0.8)
    };
    for (entity, marker, mut current) in &mut markers {
        if let Some(index) = peers.iter().position(|peer| peer.id == marker.0) {
            *current = transform(&peers.swap_remove(index));
        } else {
            commands.entity(entity).despawn();
        }
    }
    for peer in peers {
        commands.spawn((
            Peer(peer.id),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            transform(&peer),
        ));
    }
}
