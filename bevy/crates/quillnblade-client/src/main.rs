mod baseline;
mod camera;
mod citadel;
mod combat;
mod dressing;
mod hearth;
mod live;
mod mist;
mod oakhaven;
mod pixel_art;
mod plaza;
mod post_process;
mod region_overlay;
mod traveler;
mod village;
mod viewmodel;
mod world_render;

use bevy::prelude::*;
use bevy::window::WindowResolution;
use quillnblade_core::ValleyWorld;

use crate::camera::{CameraRigPlugin, PlayerRig, ValleyWorldRes};
use crate::post_process::PostProcessPlugin;
use crate::viewmodel::ViewmodelPlugin;
use crate::world_render::WorldRenderPlugin;

fn main() {
    let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
    let rig = PlayerRig::from_world(&world);

    let mut app = App::new();
    baseline::Baseline::configure(&mut app);
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Quill & Blade — QUILL VIEW (2D) | [TAB] Flip | [WASD] Move".into(),
                    resolution: WindowResolution::new(1280, 720),
                    #[cfg(target_arch = "wasm32")]
                    canvas: Some("#game".into()),
                    #[cfg(target_arch = "wasm32")]
                    fit_canvas_to_parent: true,
                    #[cfg(target_arch = "wasm32")]
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                // Resolve workspace-root `assets/` cleanly whether launched via `cargo run`
                // from workspace root or from `crates/quillnblade-client`.
                file_path: resolve_assets_path(),
                watch_for_changes_override: Some(!cfg!(target_arch = "wasm32")),
                #[cfg(target_arch = "wasm32")]
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            }),
    )
    .insert_resource(ValleyWorldRes(world))
    .insert_resource(rig)
    .insert_resource(AmbientLight {
        color: Color::srgb(0.82, 0.84, 0.80),
        brightness: 560.0,
        ..default()
    })
    .add_plugins((
        PostProcessPlugin,
        CameraRigPlugin,
        WorldRenderPlugin,
        ViewmodelPlugin,
        combat::CombatPlugin,
        traveler::TravelerPlugin,
        village::VillagePlugin,
        region_overlay::RegionOverlayPlugin,
        live::LivePlugin,
        mist::MistPlugin,
    ))
    .run();
}

#[cfg(not(target_arch = "wasm32"))]
fn resolve_assets_path() -> String {
    if let Ok(path) = std::env::var("QNB_ASSETS") {
        return path;
    }
    let workspace_assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("assets");
    workspace_assets.to_string_lossy().into_owned()
}

#[cfg(target_arch = "wasm32")]
fn resolve_assets_path() -> String {
    browser_asset_root()
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/web/session.js")]
extern "C" {
    #[wasm_bindgen(js_name = browserAssetRoot)]
    fn browser_asset_root() -> String;
}
