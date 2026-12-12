//! Opt-in, fixed village route for capture and frame-time comparisons.
use bevy::prelude::*;
use quillnblade_core::{Scope, ValleyWorld};

use crate::camera::{PlayerRig, ValleyWorldRes};

#[derive(Resource)]
pub struct Baseline {
    frames_ms: Vec<f32>,
    next_shot: usize,
    #[cfg(target_arch = "wasm32")]
    first_update: bool,
    #[cfg(not(target_arch = "wasm32"))]
    timing_only: bool,
    #[cfg(not(target_arch = "wasm32"))]
    directory: std::path::PathBuf,
}

impl Baseline {
    pub fn configure(app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        let Some(directory) = std::env::var_os("QNB_BASELINE_DIR") else {
            return;
        };
        #[cfg(not(target_arch = "wasm32"))]
        let directory = {
            let path = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&path).expect("create QNB_BASELINE_DIR");
            path
        };
        #[cfg(target_arch = "wasm32")]
        if !browser_baseline() {
            return;
        }
        app.insert_resource(Self {
            frames_ms: Vec::new(),
            next_shot: 0,
            #[cfg(target_arch = "wasm32")]
            first_update: true,
            #[cfg(not(target_arch = "wasm32"))]
            timing_only: std::env::var_os("QNB_BASELINE_TIMING_ONLY").is_some(),
            #[cfg(not(target_arch = "wasm32"))]
            directory,
        });
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(module = "/web/session.js")]
extern "C" {
    #[wasm_bindgen(js_name = browserBaseline)]
    fn browser_baseline() -> bool;
    #[wasm_bindgen(js_name = reportBrowserBaseline)]
    fn report_browser_baseline(report: &str, first_update: bool);
}

const SHOTS: [(f32, &str); 7] = [
    (6.5, "spawn-quill"),
    (8.5, "spawn-blade"),
    (10.5, "tavern-approach-quill"),
    (12.5, "tavern-approach-blade"),
    (14.5, "well-quill"),
    (16.5, "well-blade"),
    (18.5, "well-midpoint"),
];

pub fn run_route(
    baseline: Option<ResMut<Baseline>>,
    mut rig: ResMut<PlayerRig>,
    valley: Res<ValleyWorldRes>,
    time: Res<Time<Real>>,
    window: Query<&Window, With<bevy::window::PrimaryWindow>>,
    #[cfg(not(target_arch = "wasm32"))] mut commands: Commands,
) {
    let Some(mut baseline) = baseline else { return };
    #[cfg(target_arch = "wasm32")]
    if std::mem::take(&mut baseline.first_update) {
        report_browser_baseline("", true);
    }
    let t = time.elapsed_secs();
    let world = &valley.0;
    let spawn = Vec2::new(world.spawn_pos[0], world.spawn_pos[2]);
    let tavern = Vec2::new(world.town_center[0] - 10., 101.);
    let well = Vec2::new(world.town_center[0], 103.5);
    let path = |start, end, begin: f32| {
        let progress = ((t - begin) / 1.25_f32).clamp(0., 1.);
        Vec2::lerp(start, end, progress)
    };
    let (position, yaw, pitch) = if t < 9. {
        (spawn, 0., 0.09)
    } else if t < 13. {
        (path(spawn, tavern, 9.), 0.16, 0.04)
    } else {
        (path(tavern, well, 13.), 0., -0.04)
    };
    let transition = |start: f32| ((t - start) * 1.8_f32).clamp(0., 1.);
    let dive = if t < 9. {
        transition(7.)
    } else if t < 13. {
        transition(11.)
    } else if t < 17. {
        transition(15.)
    } else if t < 18.1 {
        1. - transition(17.)
    } else if t < 18.75 {
        transition(18.1).min(0.5)
    } else if t < 20. {
        (0.5 - transition(18.75)).max(0.)
    } else {
        transition(20.) - transition(21.)
    };
    rig.pos = Vec3::new(
        position.x,
        ValleyWorld::terrain_height(position.x, position.y, world.seed),
        position.y,
    );
    rig.yaw = yaw;
    rig.pitch = pitch;
    rig.dive_t = dive;
    rig.target_scope = if dive >= 0.5 {
        Scope::Blade
    } else {
        Scope::Quill
    };
    rig.is_moving = (9.0..10.25).contains(&t) || (13.0..14.25).contains(&t);
    rig.bob_phase = t * 8.5;

    if (6.0..22.0).contains(&t) {
        baseline.frames_ms.push(time.delta_secs() * 1000.);
    }
    if let Some(&(at, label)) = SHOTS.get(baseline.next_shot)
        && t >= at
    {
        baseline.next_shot += 1;
        let size = window
            .single()
            .map(|w| [w.physical_width(), w.physical_height()])
            .ok();
        info!(
            "QNB shot {label}: seed={:#x} position={:?} yaw={yaw:.3} pitch={pitch:.3} dive={dive:.3} viewport={size:?} internal={}x{}",
            world.seed,
            rig.pos,
            crate::post_process::LOW_RES_WIDTH,
            crate::post_process::LOW_RES_HEIGHT
        );
        #[cfg(not(target_arch = "wasm32"))]
        if !baseline.timing_only {
            use bevy::render::view::screenshot::{Screenshot, save_to_disk};
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(
                    baseline.directory.join(format!("{label}.png")),
                ));
        }
    }
    if t >= 22. && !baseline.frames_ms.is_empty() {
        let frames = &mut baseline.frames_ms;
        frames.sort_by(f32::total_cmp);
        let percentile = |p: f32| frames[((frames.len() as f32 * p).ceil() as usize) - 1];
        let report = format!(
            "QNB route: frames={} median_ms={:.2} p95_ms={:.2}",
            frames.len(),
            percentile(0.50),
            percentile(0.95)
        );
        info!("{report}");
        frames.clear();
        #[cfg(target_arch = "wasm32")]
        report_browser_baseline(&report, false);
        #[cfg(not(target_arch = "wasm32"))]
        if let Err(error) = std::fs::write(baseline.directory.join("frame-times.txt"), report) {
            error!("Could not write frame times: {error}");
        }
    }
}
