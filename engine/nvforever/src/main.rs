//! nvforever — the NVForever game binary. Started with no argument that chooses a world or
//! a mode (`MODE_ARGS`; e.g. double-clicked, or with `--data` and window or sound switches
//! only) it is the game on its main menu, as `--play --menu`. `--explore`, or `--cell`,
//! `--pos` and the other world arguments without `--play`, open the free-camera explorer:
//! terrain and objects of a worldspace from the user's own game data, streamed around the
//! camera (docs/design/layer3.md). Read-only: plugins and archives are only read.
//! Without `--esm-schema`, `--nif-schema` and NVF_PLAY_SCRIPT_FUNCTIONS the schemas are
//! looked for in `schemas/` beside the program (the release archive's layout,
//! tools/release/README-release.md), else in the build's checkout.
//!
//! Keys: W/A/S/D move, Q/E down/up, Shift faster, right mouse drag look, wheel speed,
//! F12 screenshot, Esc quit. With `--play` the camera is the player instead (Layer 4,
//! `nvf-play`: walking with collision, activation, menus; docs/design/layer4-play.md),
//! Esc opens the pause menu (Continue / Save / Load / Settings / Quit; the settings page
//! switches what `settings.rs` and `nvf_play::settings` list while the game runs) and
//! closes the open menu. `--play --menu` opens on the main menu (`nvf_play::main_menu`).

/// The console lines written before the log is up, with the player's home folder hidden
/// like every logged line (crash.rs, Privacy). Shadows `std::eprintln!` in this crate.
macro_rules! eprintln {
    ($($t:tt)*) => {
        $crate::crash::eprint_line(format_args!($($t)*))
    };
}

mod activators;
#[cfg(target_os = "android")]
mod android;
#[cfg(any(target_os = "android", test))]
mod touch;
#[cfg(any(target_os = "android", test))]
mod android_controller;
#[cfg(any(target_os = "android", test))]
mod android_loading;
#[cfg(any(target_os = "android", test))]
mod android_render_diagnostics;
#[cfg(any(target_os = "android", test))]
mod android_render_admission;
mod mobile_performance;
mod quality_governor;
mod gpu_choice;
mod gpu_occlusion;
mod texture_size;
// Physical keyboard and mouse on iPad (UIKit through ios_input.m, built by build.rs).
#[cfg(target_os = "ios")]
mod ios_input;
mod fos_start;
mod reports;
mod native_crash;
mod exit_watch;
mod log_queue;
mod run_end;
mod stall_watch;
#[cfg(target_os = "linux")]
mod native_crash_unix;
mod camera_overlay;
mod nif_mirror;
mod codemod_anim;
mod codemod_anim_ik;
mod codemod_motion;
mod codemod_motion_debug;
mod codemod_rig;
mod codemod_ui_menus;
mod codemod_devtools;
mod codemod_world_sim;
mod codemod_gltf;
mod codemod_content;
mod codemod_hud;
mod codemod_probe;
mod codemod_projectiles;
mod codemod_vfx;
mod codemod_vehicles;
mod codemod_visual;
mod codemod_weather;
mod codemod_world_builder;
mod codemod_render_fx;
mod view_hold;
mod nif_attachments;
mod extra_camera;
// Authored record builders are loaded once for the engine test binary.
#[cfg(test)]
#[path = "../../../crates/fnv-game/tests/common/mod.rs"]
mod authored_test_records;
mod anim_paths;
mod actor_feet;
mod tumble;
mod menu_view;
mod turret_aim;
mod actor_jumps;
mod actor_materials;
mod anim_objects;
mod anim_state;
mod actor_groups;
mod actor_scale;
mod actors;
mod attack_anims;
mod authored_pose;
mod cell_buffer;
mod cell_resets;
mod cloud_noise;
mod cloud_shadows;
mod medium;
mod medium_air;
mod medium_air_compose;
mod medium_air_grid;
mod medium_air_local;
mod mesh_asset_sync;
mod medium_air_light;
mod volumetric_clouds;
mod volumetric_clouds_light;
mod volumetric_clouds_lightvol;
mod volumetric_clouds_model2;
#[cfg(any(test, debug_assertions, feature = "dev-aids"))]
mod volumetric_clouds_tune;
mod volumetric_clouds_wisp;
mod medium_air_demand;
mod alert;
mod anim_sounds;
mod dev_aids;
mod cpu_placement;
mod crash;
/// The process end the `nvforever` bin uses: `_exit(2)` on Linux, past the driver's teardown
/// that faults on NVIDIA (#3065, #1825).
pub use crash::exit_now;
mod events_log;
mod creature_pace;
mod creature_stance;
mod creator_view;
mod death_cam;
mod deaths;
mod decals;
#[cfg(not(target_os = "android"))]
mod deferred_present;
mod dismember;
mod distant_lights;
mod knockouts;
mod coop;
mod emote_play;
mod puppet_pipboy;
mod puppet_use;
mod mate_heads;
mod split;
mod player_knockdown;
mod detection;
mod dialogue_look;
mod door_fade;
mod draw_distance;
mod doors;
mod emittance;
mod fade;
mod face_morphs;
mod facegen;
mod flashlight;
mod flashlight_ini;
mod eye_adapt;
mod fog;
mod haze;
mod hdr;
mod hdr_calibrate;
mod aerial;
mod fly;
mod foot_ik;
mod npc_diagonal;
mod upright;
mod foreign_modules;
mod anti_lag;
mod dlss;
mod dlss_download;
mod nv_low_latency;
mod frame_warp;
mod frame_pace;
mod menu_pace;
mod frame_telemetry;
mod blit_warm;
mod benchmark;
mod handoff;
mod distant_objects;
mod full_detail;
mod furniture;
mod game_digest;
mod graphics;
mod grass;
mod grass_fire_fx;
mod head_look;
mod rigid_head_probe;
mod idles;
mod light_shadow_casters;
mod anim_probe;
mod lamp_probe;
mod light_shadow_detail;
mod light_shadows;
mod lights;
mod photo_lights;
mod atmo_luts;
mod cloud_archetypes;
mod physical_aerial;
mod physical_aerial_hook;
mod physical_ibl;
mod lut;
mod tone_presets;
mod tool_panel;
mod preset_editor;
mod limbs;
mod lips;
mod memory_budget;
mod wine;
mod gpu_poll;
mod pilot;
mod pilot_frame;
mod pipeline_gate;
// Why the renderer is not on Vulkan, said once at start (#7294).
mod backend_note;
mod pipeline_disk_cache;
mod pipeline_prewarm;
mod lockpick_view;
mod roulette_view;
mod blackjack_view;
mod body_weapons;
mod body_watch;
#[cfg(feature = "dialogue-model-capture")]
pub mod dialogue_capture;
mod terminal_view;
mod scope_lens;
mod scope_view;
mod poker_view;
mod slots_view;
mod caravan_pot;
mod caravan_view;
mod card_shape;
mod fillet_stage;
mod darts_arm;
mod darts_world;
mod pool_world;
mod slots_seat;
mod armwrestle_arm;
mod armwrestle_end;
mod armwrestle_free_arm;
mod armwrestle_view;
// The drinking contest's win shot: one camera on the dancing winner, lit (drink_stage.rs).
mod drink_stage;
mod lod;
mod locomotion;
mod combat_face;
mod combat_stance;
mod combat_tactics;
mod console_toggles;
#[cfg(windows)]
mod launch_console;
mod npc_combat;
mod destroyed;
mod npc_grenades;
mod npc_stimpaks;
mod use_weapon;
mod ui_attach;
mod provoked;
mod weapons;
mod lodgen;
mod nav;
mod object_anims;
mod outfits;
mod own_sounds;
mod pipboy_arm;
mod dialogue_pipboy;
mod pipboy_check;
mod pipboy_controls;
mod pipboy_ready;
mod player_body;
mod stealth_field;
mod stray_commands;
mod post;
mod quality;
mod quality_probe;
mod particles;
mod shot_fx;
mod ragdoll;
mod swing_traps;
mod wrecks;
mod talk_clips;
mod readahead;
mod reflection;
mod reflection_sky;
mod scene_cube;
mod rtgi_collect;
mod rtgi_volume;
mod rtgi_window;
mod rt_settings;
mod rt_shadows;
mod minimap_render;
mod refraction;
mod residents;
mod resurrect;
mod appearance;
mod script_look;
mod script_sequences;
mod ripples;
mod settings;
mod iron_sights;
mod head_bob;
mod view_sway;
mod weapon_lower;
mod sprint_view;
mod third_motion;
mod setup;
mod shadow_anchor;
mod shadow_probe;
mod shadow_rate;
mod shadow_thin;
mod shafts;
mod heat_haze;
mod sun_heightfield;
mod bokeh;
mod imagespace;
mod imposters;
mod sky;
mod solid_cores;
mod night_sky;
mod start_times;
mod sun_visibility;
mod weather_fx;
#[cfg(any(test, debug_assertions, feature = "dev-aids"))]
mod weather_preview;
mod limping;
mod nav_bodies;
mod sneaking;
mod swimming;
mod ssao;
mod ssao_lighting;
mod sss;
mod ssgi;
// The thin surface buffer (#6151), slice S1: plumbing behind a developer aid.
mod surface_buffer;
mod taa;
mod fg_presenter;
mod ffx_api;
mod fg_ui_layer;
mod frame_gen;
mod fsr;
#[cfg(target_os = "macos")]
mod metalfx;
mod upscaler;
mod speech_look;
mod stream_pace;
mod stress_sample;
mod profile;
mod perf_overlay;
mod place_layers;
mod occlusion;
#[cfg(any(test, debug_assertions, feature = "dev-aids"))]
mod room_beam_census;
#[cfg(any(test, debug_assertions, feature = "dev-aids"))]
mod env_light_log;
mod rooms;
mod terrain;
mod terrain_surface;
mod mesh_terrain_blend;
mod terrain_lod;
mod terrain_parallax_ab;
mod terrain_shadows;
mod terrain_wireframe;
mod texture_swap;
mod effect_particles;
mod effect_shaders;
mod vats_highlight;
mod tree;
mod treelod;
mod ui_project;
mod river_flow;
mod underwater;
mod underwater_caustics;
mod vigor_view;
mod walk_probe;
mod water;
mod weapon_models;
mod wind_dust;
mod window_icon;
mod window_mode;
mod keep_awake;
mod world;
mod worldspace;
mod zones;

use bevy::image::{ImageAddressMode, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use clap::Parser;
use fly::FlyCam;
use fnv_world::land::{load_land, LandParts, SIDE};
use nvf_assets::{ArchivePlugin, GameData, ModelCache, TextureCache};
use std::path::PathBuf;
use terrain::{TerrainCache, TerrainSettings};
use world::{game_to_bevy, Streamer, WorldData};

const MASTERS: [&str; 10] = [
    "FalloutNV.esm",
    "DeadMoney.esm",
    "HonestHearts.esm",
    "OldWorldBlues.esm",
    "LonesomeRoad.esm",
    "GunRunnersArsenal.esm",
    "ClassicPack.esm",
    "MercenaryPack.esm",
    "TribalPack.esm",
    "CaravanPack.esm",
];

/// NVForever: Fallout: New Vegas on your own game data.
///
/// With no argument that chooses a world or a mode it opens on the main menu (as
/// `--play --menu`). The free-camera explorer needs `--explore`, or `--cell`, `--pos` or
/// another world argument without `--play`. Without the schema options the schemas are
/// read from `schemas/` beside the program when it is there (the release archive).
#[derive(Parser, Clone, Resource)]
#[command(name = "nvforever", version, group(clap::ArgGroup::new("pilot_mode").args(["pilot", "pilot_batch", "pilot_follow"])))]
// What --benchmark-out goes with: a benchmark or a settings sweep.
#[command(group(clap::ArgGroup::new("benchmark_runs").args(["benchmark", "benchmark_sweep"]).multiple(true)))]
struct Args {
    /// On Windows, use the parent terminal or open a console for this game run.
    #[cfg(windows)]
    #[arg(long)]
    console: bool,
    /// Carries the Android launcher's renderer defaults across an in-app restart.
    #[cfg(any(target_os = "android", test))]
    #[arg(id = "android_player_start", long = "android-player-start", hide = true)]
    _android_player_start: bool,
    /// The game's folder or its Data folder (read-only). Defaults to $NVFOREVER_DATA, else
    /// the folder stored in NVForever.ini, else it is asked for (setup.rs). After start-up
    /// it is always the Data folder.
    #[arg(long, env = "NVFOREVER_DATA")]
    data: Option<PathBuf>,
    /// Plugins in load order (default: those turned on in NVForever's own plugins.txt in
    /// its home; with --data, the base game and the DLC masters present).
    #[arg(long, num_args = 1.., default_values_t = MASTERS.map(String::from))]
    plugins: Vec<String>,
    /// A Mod Organizer 2 instance folder: its profile's mods are merged over Data and its
    /// plugins load, with MO2 closed (issue #1526).
    #[arg(long, value_name = "INSTANCE")]
    mo2: Option<PathBuf>,
    /// The profile in that instance (default: the instance's selected_profile).
    #[arg(long, value_name = "NAME")]
    profile: Option<String>,
    /// An enabled mod folder, lowest priority first. Repeat for each folder. The launcher
    /// passes these. The game does not read `mod-order.txt`. With none, every mod folder
    /// is a layer in name order, and folder on/off is not applied.
    #[arg(long = "mod-layer")]
    mod_layers: Vec<PathBuf>,
    /// Disable all code mods for this run.
    #[arg(long)]
    no_codemods: bool,
    /// Load an extra code-mod folder and allow reloading that folder from the console.
    #[arg(long, value_name = "FOLDER")]
    codemod: Option<PathBuf>,
    /// Enable Code Mods 0.3 live dev mode (file-watcher hot-reload & sandboxed REPL).
    #[arg(long)]
    codemod_dev: bool,
    /// Open Code Mod DevTools on boot when developer mode is enabled (test aid).
    #[arg(long)]
    codemod_dev_open: bool,
    /// Record schema directory.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schemas/fnv"))]
    esm_schema: PathBuf,
    /// NIF schema directory.
    #[arg(long, default_value = concat!(env!("CARGO_MANIFEST_DIR"), "/../../schemas/nif"))]
    nif_schema: PathBuf,
    /// Worldspace Editor ID or FormID.
    #[arg(long, default_value = "WastelandNV")]
    world: String,
    /// Start in this exterior cell: Editor ID (e.g. Goodsprings) or "x,y".
    #[arg(long, default_value = "Goodsprings", allow_hyphen_values = true)]
    cell: String,
    /// Start at this game position "x,y,z" instead of above the cell's centre.
    #[arg(long, allow_hyphen_values = true)]
    pos: Option<String>,
    /// Compass heading in degrees (0 north, 90 east).
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    heading: f32,
    /// Pitch in degrees (negative looks down).
    #[arg(long, default_value_t = -10.0, allow_hyphen_values = true)]
    pitch: f32,
    /// Cells loaded around the camera's cell in each direction (2: the 5 x 5 cells of
    /// the game's uGridsToLoad=5, its default and the owner's INI value).
    #[arg(long, default_value_t = 2)]
    radius: i32,
    /// Time of day in hours (0-24). Direct starts default to noon.
    #[arg(long)]
    hour: Option<f32>,
    /// Weather Editor ID or load-order FormID, kept for the whole run (default: the
    /// weather system's rolls, docs/spec-notes/world.md §6; the parity lab's frames pin it).
    #[arg(long)]
    weather: Option<String>,
    /// During play, fade to this weather Editor ID, hold it briefly, then fade back to --weather
    /// (a developer aid, dev_aids.rs: a release build does not know the option).
    #[cfg(any(test, debug_assertions, feature = "dev-aids"))]
    #[arg(long, requires_all = ["play", "weather"], conflicts_with = "still_sky")]
    preview_weather: Option<String>,
    /// Seed of the weather rolls (default: a fixed one, so every run rolls the same).
    #[arg(long)]
    weather_seed: Option<u64>,
    /// A loaded game's weather: shown at the start and kept while the weather system
    /// lists it (not a pin, unlike --weather).
    #[arg(skip)]
    start_weather: Option<String>,
    /// A loaded game's GameDaysPassed, for the sky alone ([`start_days`]).
    #[arg(skip)]
    sky_day: Option<f32>,
    /// Override the weather's fog distances: "near,far" in game units.
    #[arg(long)]
    fog: Option<String>,
    /// Distant object LOD blocks out to this distance in game units (the game's
    /// fBlockLoadDistance; default the owner's INI value) [hypothesis: lod.rs]; the
    /// terrain reaches at least as far. 0 drops only the object blocks: --no-lod turns
    /// off all distant LOD (terrain, water, objects and trees).
    #[arg(long, default_value_t = 125_000.0)]
    lod_distance: f32,
    /// Distant terrain LOD chunks (and the distant water on them) out to this distance in
    /// game units, or to --lod-distance when that is larger (default calibrated at one
    /// pose above Goodsprings, #3055) [observed + hypothesis: lod.rs].
    #[arg(long, default_value_t = 250_000.0)]
    lod_terrain_distance: f32,
    /// Finest terrain LOD (level 4) within this distance (fBlockLoadDistanceLow).
    #[arg(long, default_value_t = 50_000.0)]
    lod_near_distance: f32,
    /// Coarser terrain LOD splits while the camera is nearer than this x its side
    /// (fSplitDistanceMult).
    #[arg(long, default_value_t = 1.5)]
    lod_split: f32,
    /// Distant trees drawn as billboards out to this distance (fTreeLoadDistance), at most
    /// --lod-distance: the Tree distance slider's start (a kept or moved slider wins); 0:
    /// none, whatever the slider.
    #[arg(long, default_value_t = 40_000.0)]
    tree_distance: f32,
    /// Do not draw distant LOD.
    #[arg(long)]
    no_lod: bool,
    /// Draw every room of an interior: no room and portal culling (rooms.rs).
    #[arg(long)]
    no_room_culling: bool,
    /// Occlusion planes hide nothing (rooms.rs, occlusion.rs).
    #[arg(long)]
    no_occlusion_planes: bool,
    /// Use the occlusion planes of exterior cells too (off by default: some poke out of
    /// their walls and would hide what is seen over them; occlusion.rs).
    #[arg(long)]
    occlusion_planes_outdoors: bool,
    /// Seconds a streamed cell takes to fade in or out against the distant LOD; 0 swaps
    /// at once (fade.rs).
    #[arg(long, default_value_t = 1.0)]
    cell_fade: f32,
    /// Do not generate distant terrain from the landscape records; draw only the game's
    /// LOD chunks (docs/design/generated-lod.md).
    #[arg(long)]
    no_lodgen: bool,
    /// Generated terrain replaces the game's level-4 LOD within this many 4-cell chunks.
    #[arg(long, default_value_t = 4)]
    lodgen_radius: i32,
    /// Generated terrain: diffuse texels per chunk side (power of two; normals get half).
    #[arg(long, default_value_t = 1024)]
    lodgen_res: usize,
    /// Generated terrain: mesh vertex step in landscape grid vertices (1, 2, 4, 8, 16 or 32).
    #[arg(long, default_value_t = 2)]
    lodgen_step: usize,
    /// Game days passed at the start of a new game, whole days (default: the GameDaysPassed
    /// global). A loaded save keeps its own game day; only the sky of a save made before
    /// saves held the day starts on this, until it follows the game.
    #[arg(long)]
    day: Option<f32>,
    /// Do not apply the image-space grade (the worldspace's image space and the weather's
    /// adapters, an interior cell's own image space), for comparisons.
    #[arg(long)]
    no_grade: bool,
    /// Put an image space modifier on the screen, by Editor ID or 0xFormID, for looking
    /// at one outside the scripts that play it: an animated one plays again and again, a
    /// second apart; with `@<seconds>` it is held at that time after its start
    /// (docs/spec-notes/image-modifiers.md §6). Repeatable.
    #[arg(long, value_name = "MODIFIER[@SECONDS]")]
    imod: Vec<String>,
    /// Play this image space modifier (Editor ID or 0xFormID) when the player dies, on
    /// top of the death camera's own blur (`death_cam.rs`).
    #[arg(long, value_name = "MODIFIER")]
    death_imod: Option<String>,
    /// The sun casts shadows; with --play it does unless --no-sun-shadows is given (owner
    /// 2026-10-26, once the first-person flicker was fixed; off from 2026-10-13 for their
    /// frame cost and that flicker). Runs without --play (screenshots, the parity lab)
    /// keep them off: the original game casts no sun shadows from the world
    /// (docs/spec-notes/world.md §6, "Sun path and shadows").
    /// `--sun-shadows=performance` chooses the cheaper mode (shadow_rate.rs); a bare
    /// `--sun-shadows` or `=quality` the default one.
    #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "quality", require_equals = true)]
    sun_shadows: Option<shadow_rate::SunShadowMode>,
    /// With --play: the sun casts no shadows (the settings page turns them on and off too).
    #[arg(long, conflicts_with = "sun_shadows")]
    no_sun_shadows: bool,
    /// Sun shadows reach this far from the camera (game units), with --sun-shadows or when
    /// turned on from the settings page; 0 keeps them off.
    #[arg(long, default_value_t = sky::DEFAULT_SHADOW_DISTANCE)]
    shadow_distance: f32,
    /// Test aid: beyond 1,000 units of the camera a placed object casts no shadow when its
    /// bounding radius is under this part of its distance (its angular size in radians;
    /// shadow_thin.rs); 0, the default, lets everything cast as far as the shadows reach.
    #[arg(long, default_value_t = shadow_thin::DEFAULT_RATIO)]
    shadow_thin: f32,
    /// ALC shadows (All Lights Cast): placed lights (lamps, fires, spot lights), muzzle
    /// flashes and explosions cast shadows within the shadow distance
    /// (light_shadows.rs): `--light-shadows=performance` draws their maps less often, a
    /// bare `--light-shadows` or `=quality` the default one, `=off` none (the default).
    /// Once any setting is saved, NVForever.ini's ALC shadows row wins over this flag.
    #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "quality", require_equals = true)]
    light_shadows: Option<light_shadows::LightShadowMode>,
    /// Samples per pixel for anti-aliasing: 1 (off), 2, 4 or 8. The cut-out edges of
    /// alpha-tested shapes (plants, fences, hair, grass) are smoothed with it too, like
    /// the game's transparency multisampling; with 1 they are tested per pixel.
    #[arg(long, default_value_t = 4)]
    #[cfg_attr(any(target_os = "android", test), arg(default_value_if("android_player_start", "true", "1")))]
    msaa: u32,
    /// Do not grow grass on the landscape (docs/spec-notes/grass.md).
    #[arg(long)]
    no_grass: bool,
    /// Grass is drawn in full up to this distance in game units (the game's
    /// fGrassStartFadeDistance; default the owner's INI value).
    #[arg(long, default_value_t = 7000.0)]
    grass_distance: f32,
    /// Grass goes over this distance beyond --grass-distance (the game's fGrassFadeRange).
    #[arg(long, default_value_t = 1000.0)]
    grass_fade_range: f32,
    /// Multiplier on every grass type's density (1: as the records say).
    #[arg(long, default_value_t = 1.0)]
    grass_density: f32,
    /// Factors on the ambient light and on the sun's light for grass, "ambient,sun"
    /// (docs/spec-notes/grass.md §5).
    #[arg(long, default_value = "1.3,0.25")]
    grass_light: String,
    /// Edge of the squares that each get one candidate plant per grass type, in game units
    /// (the game's iMinGrassSize; larger: sparser grass).
    #[arg(long, default_value_t = 80.0)]
    grass_min_size: f32,
    /// World units per terrain texture repeat (the game's is 256 [observed;
    /// docs/spec-notes/world.md §3 "Texture repeat"]).
    #[arg(long, default_value_t = 256.0)]
    terrain_tile: f32,
    /// Draw and collide the landscape on its stored triangles, not smoothed (#2149,
    /// `nvf_play::smooth_terrain`; the settings page's Smooth terrain row); the same as
    /// `--smooth-terrain off`, and wins over it.
    #[arg(long)]
    no_smooth_terrain: bool,
    /// How the landscape is smoothed: `off`, `2x2`, `4x4` (the default) or `4x4-near` (4 x 4
    /// near the camera, 2 x 2 further; #2676, `nvf_play::smooth_terrain`). Once any setting is
    /// saved, NVForever.ini's Smooth terrain row wins over this flag, as for every row.
    #[arg(long, value_name = "off|2x2|4x4|4x4-near", value_parser = parse_smoothing)]
    smooth_terrain: Option<nvf_play::smooth_terrain::Smoothing>,
    /// Do not draw models whose path contains any of these texts (diagnostics).
    #[arg(long, value_delimiter = ',')]
    hide: Vec<String>,
    /// Render, save a PNG here once the cells around the start are loaded, and exit.
    #[arg(long)]
    screenshot: Option<PathBuf>,
    /// Window size "WxH" (also the screenshot size).
    #[arg(long, default_value = "1280x800")]
    size: String,
    /// The window: `windowed` (of --size) or `borderless` (borderless full screen on the
    /// display chosen in Display settings, the primary display until one is chosen). With
    /// --play the settings page's Display group switches it too.
    #[arg(long, value_enum, default_value_t = window_mode::WindowChoice::Windowed)]
    #[cfg_attr(any(target_os = "android", test), arg(default_value_if("android_player_start", "true", "borderless")))]
    window: window_mode::WindowChoice,
    /// The game's field-of-view setting in degrees (fDefaultFOV, default 75): the horizontal
    /// angle at 4:3; other aspects keep its vertical angle, so 16:9 is wider (75 → 91.3°
    /// horizontal) [hypothesis; docs/spec-notes/camera.md].
    #[arg(long, default_value_t = 75.0)]
    fov: f32,
    /// The field of view the first-person arms and weapon are drawn with, degrees as --fov
    /// counts them (fDefault1stPersonFOV, default 55; `player_body::FIRST_PERSON_FOV`):
    /// smaller draws them bigger and closer, larger smaller and further off. The world's
    /// view stays as --fov sets it.
    #[arg(long, default_value_t = player_body::FIRST_PERSON_FOV)]
    viewmodel_fov: f32,
    /// Added to the z of --pos (e.g. the eye height above a captured player position).
    #[arg(long, default_value_t = 0.0, allow_hyphen_values = true)]
    eye_height: f32,
    /// With --screenshot: seconds to wait after the start's cells are loaded (shaders
    /// compile meanwhile; longer to catch something moving, e.g. an --npc-travel NPC).
    #[arg(long, default_value_t = 4.0, requires = "screenshot")]
    screenshot_delay: f32,
    /// With --screenshot: also write the lab's frame document (fnv.frame/1) here.
    #[arg(long, requires = "screenshot")]
    frame_json: Option<PathBuf>,
    /// Multiplier on every light's brightness (LIGH colour × fade; 1 = as stored).
    #[arg(long, default_value_t = 1.0)]
    light_scale: f32,
    /// Test aid: fly forward at this speed (game units per second).
    #[arg(long, default_value_t = 0.0)]
    auto_fly: f32,
    /// Test aid: game time passes at this many game hours per real second (0: it stands
    /// still). Logs a "time-lapse" sample of the sun and light colours at every whole hour.
    #[arg(long, default_value_t = 0.0)]
    time_scale: f32,
    /// Test aid with --time-scale: also save a screenshot in this folder at every whole hour.
    #[arg(long, requires = "time_scale")]
    timelapse: Option<PathBuf>,
    /// Test aid with --timelapse: game minutes between saved frames (60: one per hour; a
    /// few minutes give frames for a video).
    #[arg(long, default_value_t = 60.0, requires = "timelapse")]
    timelapse_step: f32,
    /// Test aid: exit with success after this many seconds (smoke tests).
    #[arg(long)]
    run_seconds: Option<f32>,
    /// Do not draw the text overlay (implied by --frame-json, and by --play unless
    /// --overlay is given).
    #[arg(long)]
    no_overlay: bool,
    /// Where the game's threads run on a processor whose L3 cache is split into domains
    /// of different sizes (dual-CCD X3D Ryzens): `auto` puts them on the largest L3,
    /// `off` leaves them on every processor (cpu_placement.rs). Wins over NVForever.ini's
    /// `[Settings] cpu-cache-placement` for this run; without either, `auto`.
    #[arg(long, value_enum)]
    cpu_cache_placement: Option<cpu_placement::Mode>,
    /// Show the frame rate counter, the performance overlay (perf_overlay/; a switch on the
    /// settings page too, its rows as the settings give them). Once any setting is saved, NVForever.ini's Frame rate counter
    /// switch wins over this flag, as for every switch.
    #[arg(long)]
    fps: bool,
    /// Latency reduction: AMD Anti-Lag or NVIDIA low latency through Vulkan, whichever the
    /// GPU's driver has, the driver keeping the CPU from preparing frames ahead of the GPU
    /// (anti_lag.rs, nv_low_latency.rs). Once any setting is saved,
    /// NVForever.ini's Latency reduction switch wins over this flag, as for every switch.
    #[arg(long)]
    latency_reduction: bool,
    /// Frame generation: `fsr` (the default with no value) for FSR 3.1's, a frame made between
    /// each two real frames from optical flow and the motion the upscaler gets (frame_gen.rs; needs
    /// --upscaler fsr or dlss, any mode, and vsync), or `dlss` for NVIDIA's DLSS Frame Generation
    /// through Streamline (dlss/frame_gen.rs; needs DLSS's frame generation files, an upscaler and
    /// vsync off), or `off`. Turns latency reduction on with it. Once any setting is saved,
    /// NVForever.ini's Frame generation row wins over this flag, as for every row.
    #[arg(long, num_args = 0..=1, default_missing_value = "fsr", value_parser = parse_frame_generation)]
    frame_generation: Option<frame_gen::FrameGenKind>,
    /// With --play: draw the text overlay (the developer's position, loading counts and
    /// key help), which the game leaves off (owner, list 5 item 68); the settings page's
    /// Developer group turns it on and off too.
    #[arg(long, conflicts_with = "no_overlay")]
    overlay: bool,
    /// The look: `vanilla` (the picture the parity and picture checks compare) or
    /// `enhanced` (ambient occlusion, finer and longer sun shadows, bloom, sharpening,
    /// 16x anisotropic filtering, sun shafts, screen-space water reflections; each also on
    /// the settings page, which also offers FXAA, SMAA or temporal anti-aliasing instead of --msaa;
    /// docs/design/graphics-enhanced.md). Default: vanilla (`graphics::PLAY_DEFAULT`); test
    /// runs (--screenshot, --timelapse, --frame-json, --run-seconds) always default to it.
    #[arg(long, value_enum)]
    graphics: Option<graphics::Preset>,
    /// FSR 3.1 upscaling (frame generation: --frame-generation). Replaces other anti-aliasing while on.
    /// Saved Graphics settings take precedence in normal play, as for other switches. The older
    /// form of `--upscaler fsr --upscaler-quality <mode>` (`off`: no upscaler); given with
    /// --upscaler, both must say the same. Off when neither is given.
    #[arg(long, value_enum)]
    fsr: Option<graphics::FsrMode>,
    /// The upscaler: off, fsr (FSR 3.1), sgsr2 (SGSR 2), dlss (NVIDIA DLSS through Streamline, with
    /// NVIDIA's files in the dlss folder beside the program; upscaler.rs, dlss/), bilinear (the
    /// scene drawn smaller and stretched, any GPU; upscaler/scale.rs) or metalfx, at
    /// --upscaler-quality. Saved Graphics settings take precedence in normal play, as for other
    /// switches. Streamline is loaded when the start chooses DLSS or the files are in the dlss
    /// folder; then every switch takes effect at once.
    #[arg(long, value_enum)]
    upscaler: Option<upscaler::Upscaler>,
    /// The quality of --upscaler fsr or dlss (default: quality). Native AA reconstructs at
    /// full resolution (DLSS: DLAA).
    #[arg(long, value_enum)]
    upscaler_quality: Option<upscaler::UpscaleQuality>,
    /// The DLSS model: default (NVIDIA's pick for each mode) or NVIDIA's preset k, l, m or j
    /// (upscaler.rs `DlssModel`, docs/dlss.md). Used while DLSS draws. Saved Graphics settings
    /// take precedence in normal play, as for other switches. Default: default.
    #[arg(long, value_enum)]
    dlss_model: Option<upscaler::DlssModel>,
    /// Instead of --graphics: exactly these improvements on, by the settings page's keys
    /// (ambient-occlusion, fine-shadows, bloom, sharpen, anisotropic, light-shafts,
    /// water-reflections, water-effects, terrain-height-blend, terrain-anti-tiling, terrain-parallax, cloud-shadows, terrain-shadows, heat-haze, desert-haze, volumetric-clouds, volumetric-light, aerial-perspective, night-sky-detail, distant-lights, physical-pbr,
    /// subsurface-scattering, ssgi, screen-space-reflections, rt-bounce-light, rt-bounce-light-outdoors, rt-lamp-shadows, and mesh-terrain-blend, which no look turns on) and choices (fxaa, smaa or taa instead of --msaa;
    /// shadow-filter-hardware or shadow-filter-temporal; full-detail-7x7 or full-detail-9x9;
    /// distant-objects-8 or distant-objects-12; volumetric-clouds-performance or
    /// volumetric-clouds-high instead of volumetric-clouds, which is Normal; authored-reflections-scene,
    /// the Reflections on authored materials row's Scene, instead of its Sky and room; rt-bounce-look-softer or
    /// rt-bounce-look-pronounced instead of the bounce light's Faithful look), for comparing them one at a time.
    /// The switches on in vanilla are left on unless named off: no-glow, no-eye-adaptation,
    /// no-neon-glow, no-water-mirror, no-authored-materials, no-authored-reflections. The bounce
    /// light's outdoor part is off unless named (rt-bounce-light-outdoors, with rt-bounce-light);
    /// no-rt-bounce-light-outdoors is still taken and changes nothing.
    #[arg(long, value_delimiter = ',', conflicts_with = "graphics")]
    graphics_only: Option<Vec<String>>,
    /// Ambient occlusion on at this level whatever the look (--graphics, --graphics-only)
    /// says: `performance` (one slice direction a pixel instead of two, ssao.rs `AoLevel`) or
    /// `quality` (also a bare `--ambient-occlusion`). The settings page's Ambient occlusion row
    /// chooses Off, Performance or Quality too.
    #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "quality", require_equals = true)]
    ambient_occlusion: Option<ssao::AoLevel>,
    /// Test aid: log the mean and the slowest frame time every this many seconds (real
    /// time), for measuring what a graphics switch costs; the picture is then not held to
    /// the display's refresh (no vsync).
    #[arg(long)]
    log_frame_times: Option<f32>,
    /// Test aid with --log-frame-times: frames a second at most for this run (0: none), the
    /// settings page's Frame rate limit, which --log-frame-times otherwise leaves off with
    /// the page's row (frame_pace.rs). For checking a cap on purpose, e.g. DLSS Frame
    /// Generation's Reflex limit (#2731, #2732: set before the window's swapchain exists).
    #[arg(long, requires = "log_frame_times")]
    frame_cap: Option<u32>,
    /// Test aid with --log-frame-times: after each logged period switch to the next of
    /// these sets of improvements, in a loop, starting with the first: `;`-separated,
    /// each `vanilla`, `enhanced` or keys as for --graphics-only; `no-sun-shadows` among
    /// a set's keys switches the sun's shadows off for it (e.g. `vanilla;no-sun-shadows`);
    /// `shadow-distance=<units>`, `cascades=<n>` (n cascades spaced as before #2843, not the
    /// modes' layouts) and `shadow-thin=<ratio>` change them.
    #[arg(long, requires = "log_frame_times", allow_hyphen_values = true)]
    graphics_cycle: Option<String>,
    /// Run a benchmark suite, a named stock scene, or a camera-path TOML/JSON file; `custom`
    /// runs every scene file in <engine home>/benchmark-scenes, and a scene of that folder
    /// runs alone by its id.
    #[arg(long, value_name = "SUITE|SCENE|FILE", conflicts_with_all = [
        "play", "explore", "screenshot", "timelapse", "frame_json", "run_seconds", "auto_fly",
        "graphics_cycle", "log_frame_times", "graphics_only", "frame_generation", "npc_packages",
        "npc_travel", "npc_sit", "follow_npc", "no_actors", "cell", "world", "pos", "heading",
        "pitch", "eye_height", "hour", "weather", "weather_seed", "day", "time_scale",
    ])]
    benchmark: Option<String>,
    /// Benchmark these graphics presets in order, separated by commas.
    #[arg(long, value_enum, value_delimiter = ',', requires = "benchmark", conflicts_with = "graphics")]
    benchmark_presets: Vec<graphics::Preset>,
    /// Benchmark with placed actors and their NPC packages active.
    #[arg(long, requires = "benchmark")]
    benchmark_actors: bool,
    /// Write benchmark reports (or a settings sweep's) to this new directory.
    #[arg(long, requires = "benchmark_runs")]
    benchmark_out: Option<PathBuf>,
    /// Save one screenshot per scene and preset after the measured path.
    #[arg(long, requires = "benchmark")]
    benchmark_screenshots: bool,
    /// fresh (default): one engine process per scene. shared: one per preset, which runs
    /// the preset's world routes in order behind a black cover between scenes (torture
    /// scenes and --benchmark-actors keep one process per scene).
    #[arg(long, value_enum, requires = "benchmark")]
    benchmark_process: Option<benchmark::Process>,
    /// After the run, send the result to NVForever's report server (#5090): written first to
    /// the reports folder in the engine home, sent once. Needs reports turned on (Settings >
    /// Gameplay > Bug Reports); without them nothing is written or sent.
    #[arg(long, requires = "benchmark")]
    benchmark_upload: bool,
    /// flags (default): the look is the presets' and the command line's alone. stored: the
    /// Graphics and Display rows of NVForever.ini apply over them as in the game (the file is
    /// only read, and switches given here still win); the report lists the rows.
    #[arg(long, value_enum, requires = "benchmark")]
    benchmark_settings: Option<benchmark::SettingsSource>,
    /// on (default): every scene process draws the performance overlay's frame rate row and
    /// frame-time graph from its first frame, whatever --fps and the settings say. off: drawn
    /// without it, for measuring what it costs; the report records which, and a comparison
    /// refuses to mix the two.
    #[arg(long, value_enum, requires = "benchmark")]
    benchmark_overlay: Option<benchmark::Overlay>,
    /// Apply the game folder's quality preset (low.ini to VeryHigh.ini; steam-deck: High's
    /// without sun shadows or smooth terrain) over each look in every scene process, as the
    /// settings' Quality row sets it (no INI is read or written); a switch given here for a
    /// row the preset sets keeps its value. Not with --benchmark-settings stored or torture
    /// scenes; the report records the preset and its rows. The look's anti-aliasing stays (a
    /// Deck's first start also takes SMAA, which no switch here sets; --msaa sets multisampling).
    #[arg(long, value_enum, requires = "benchmark")]
    benchmark_quality: Option<benchmark::QualityArg>,
    /// A settings sweep: a baseline, then each Graphics row (and Display's upscaling and
    /// anti-aliasing rows) changed alone. short (the default): the list and slider ends at
    /// one scene, measured, writing sweep.json and sweep.md (a stated ceiling of ten minutes);
    /// long: every choice, restart rows in processes of their own, planned only so far
    /// (--benchmark-sweep-plan).
    /// It refuses what --benchmark refuses (its engine process is a benchmark job).
    #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "short", value_name = "short|long", conflicts_with_all = [
        "play", "explore", "screenshot", "timelapse", "frame_json", "run_seconds", "auto_fly",
        "graphics_cycle", "log_frame_times", "graphics_only", "frame_generation", "npc_packages",
        "npc_travel", "npc_sit", "follow_npc", "no_actors", "cell", "world", "pos", "heading",
        "pitch", "eye_height", "hour", "weather", "weather_seed", "day", "time_scale", "benchmark_compare",
    ])]
    benchmark_sweep: Option<benchmark::SweepMode>,
    /// With --benchmark-sweep: print the sweep's plan (the variants in order, the rows left
    /// out and why, the number of measurements) and exit without measuring.
    #[arg(long, requires = "benchmark_sweep")]
    benchmark_sweep_plan: bool,
    /// With --benchmark-sweep: the rows' values the variants change from. defaults (the
    /// default): a fresh install's, comparable across machines; stored: NVForever.ini's
    /// Graphics and Display rows (only read), as --benchmark-settings stored reads them.
    #[arg(long, value_enum, requires = "benchmark_sweep")]
    benchmark_sweep_baseline: Option<benchmark::SweepBaseline>,
    /// With --benchmark-sweep: only these rows (settings keys, comma-separated), each with the
    /// rows it needs; the others are listed as left out. For a quick check (the smoke test).
    #[arg(long, value_delimiter = ',', value_name = "KEY,...", requires = "benchmark_sweep")]
    benchmark_sweep_rows: Vec<String>,
    /// Compare two JSON benchmark reports without starting the renderer.
    #[arg(long, value_names = ["BEFORE", "AFTER"], num_args = 2, conflicts_with = "benchmark")]
    benchmark_compare: Vec<PathBuf>,
    #[arg(long, hide = true, requires = "benchmark")]
    benchmark_job: bool,
    /// Play: the camera is the player, walking with collision, activating with E
    /// (Layer 4, nvf-play) instead of the free-fly camera.
    #[arg(long)]
    play: bool,
    /// With --play: the physics rate for this run, over the settings page's Physics rate:
    /// fixed steps a second, a whole number from 60 to 160, or `fps` for Match FPS: the
    /// game's frame rate, up to what the display's pace allows (`display`, its old name, is
    /// read as it too; nvf_play::phys_rate). For quick tests; not kept.
    #[arg(long, value_name = "HZ|fps", value_parser = nvf_play::phys_rate::parse_arg)]
    physics_hz: Option<nvf_play::phys_rate::RateChoice>,
    /// The free-camera explorer (a developer's view, no player) even when no other
    /// argument chooses a world; with no such argument the game opens on its main menu.
    #[arg(long, conflicts_with = "play")]
    explore: bool,
    /// Do not draw NPCs (workstream 5, docs/design/static-actors.md).
    #[arg(long)]
    no_actors: bool,
    /// Test aid: open every door that opens in place as soon as it is drawn (doors.rs).
    #[arg(long)]
    open_doors: bool,
    /// Draw NPCs with the race's base face (no FaceGen morphs or face textures).
    #[arg(long)]
    no_facegen: bool,
    /// Tint NPCs' skin and shape their faces from their own FaceGen values alone, without
    /// adding their race's, for comparisons (docs/spec-notes/actors.md §4.2, §4.3).
    #[arg(long)]
    no_race_facegen: bool,
    /// Test aid: draw the actors that are not enabled at the start of a game (they are
    /// spawned hidden until a script enables them; docs/spec-notes/actors.md §11), e.g.
    /// to look at Joe Cobb in the saloon.
    #[arg(long)]
    show_disabled_actors: bool,
    /// How NPCs are posed: the skeleton's idle clip in a loop (the default), or the
    /// frozen bind pose (docs/spec-notes/actors.md §7).
    #[arg(long, value_enum, default_value_t = actors::ActorPose::Idle)]
    actor_pose: actors::ActorPose,
    /// Test aid with --actor-pose idle: hold every NPC at this clip time (seconds); with
    /// --actor-walk-test, at this time of the walk script (run from its start, repeatable).
    #[arg(long)]
    actor_pose_time: Option<f32>,
    /// Test aid: NPCs walk a fixed script along their forward axis at this speed (units
    /// per second): out, stop, turn, back, and a backward leg (docs/spec-notes/actors.md
    /// §8.4). Needs --actor-pose idle.
    #[arg(long)]
    actor_walk_test: Option<f32>,
    /// How NPCs' weapons are shown: holstered (the default), drawn, or not at all
    /// (docs/spec-notes/actors.md §9). Needs --actor-pose idle.
    #[arg(long, value_enum, default_value_t = weapons::WeaponMode::Holstered)]
    actor_weapons: weapons::WeaponMode,
    /// Test aid: armed NPCs draw and holster their weapon, each state held this many
    /// seconds (docs/spec-notes/actors.md §9.4).
    #[arg(long)]
    actor_weapon_test: Option<f32>,
    /// Test aid: standing NPCs within this distance of the camera (game units) turn on
    /// the spot to face it, playing their turn clips (docs/spec-notes/actors.md §8.9).
    /// Needs --actor-pose idle; not for --npc-travel travellers.
    #[arg(long, conflicts_with = "actor_walk_test")]
    actor_turn_test: Option<f32>,
    /// With --actor-walk-test: only NPCs within this distance of the start position
    /// (game units; 0 = all).
    #[arg(long, default_value_t = 0.0, requires = "actor_walk_test")]
    actor_walk_test_radius: f32,
    /// Test aid with --play: walk forward at this speed (game units per second).
    #[arg(long, default_value_t = 0.0, requires = "play")]
    auto_walk: f32,
    /// An NPC walks to a target over the navmesh: "ACTOR=TARGET", each a placed
    /// reference (Editor ID or FormID) or the target as "x,y,z" (repeatable;
    /// docs/design/navmesh.md §5); "ACTOR@x,y,z=TARGET" sets the actor off from x,y,z
    /// in its own space.
    #[arg(long)]
    npc_travel: Vec<String>,
    /// The --npc-travel paths may go over the navmesh's ledge links: the NPC drops off
    /// or jumps up the ledge (docs/spec-notes/actor-jumps.md).
    #[arg(long, requires = "npc_travel")]
    npc_ledges: bool,
    /// With --play: the quest pilot (pilot.rs, issue #2365) plays this headless
    /// walkthrough chain (`fnv.script.actions/1`) with the player character, then exits.
    /// Given several times: the chains are played one after the other in the one game.
    #[arg(long, requires = "play")]
    pilot: Vec<PathBuf>,
    /// Play independent chains from the same save in one process (JSON manifest).
    #[arg(long, requires = "play", conflicts_with_all = [
        "load", "new_game", "menu", "handoff", "run_seconds",
        "pilot_expect", "pilot_campaign", "pilot_given", "pilot_minutes", "pilot_from", "pilot_out"
    ])]
    pilot_batch: Option<PathBuf>,
    /// The headless trace of the chain at the same place in the list (`fnvtool script
    /// run --actions`): the pilot's labelled reads are compared with it.
    #[arg(long, requires = "pilot")]
    pilot_expect: Vec<PathBuf>,
    /// The pilot's chains go on from the game's own state (use with --new-game): their
    /// given states are checked as preconditions, not set.
    #[arg(long, requires = "pilot")]
    pilot_campaign: bool,
    /// With --pilot-campaign: each chain's given state is set as the headless run sets
    /// it, instead of being checked (a chain no campaign has reached yet).
    #[arg(long, requires = "pilot_campaign")]
    pilot_given: bool,
    /// The pilot's player can be hurt and runs out of ammunition (god mode is on for
    /// the pilot otherwise).
    #[arg(long, requires = "pilot_mode")]
    pilot_no_god: bool,
    /// Differences from the headless runs known not to be bugs (a JSON list of
    /// `{chain, label, reason}`): reported apart, not as divergences.
    #[arg(long, requires = "pilot_mode")]
    pilot_known: Option<PathBuf>,
    /// The game's state goes through a save and a load before each milestone is read.
    #[arg(long, requires = "pilot_mode")]
    pilot_save_load: bool,
    /// End the run and write the report after this many minutes on the pilot clock.
    /// This is real time by default and fixed-step time with `--pilot-speed`.
    #[arg(long)]
    pilot_minutes: Option<f64>,
    /// The first chain begins at this step (0-based), from the game's state as loaded: a
    /// stall replayed from a save near it (with --load).
    #[arg(long, requires = "pilot")]
    pilot_from: Option<usize>,
    /// Where the pilot writes its report (`fnv.pilot.report/1`).
    #[arg(long)]
    pilot_out: Option<PathBuf>,
    /// Shorten spoken responses to 50 ms under the silent quest pilot.
    #[arg(long, requires_all = ["pilot_mode", "no_voice"])]
    pilot_fast_voice: bool,
    /// Draw at most 15 frames per second between loading covers. Simulation stays active.
    #[arg(long, requires = "pilot_mode", conflicts_with_all = ["screenshot", "timelapse", "frame_json"])]
    pilot_low_render: bool,
    /// Run bounded 60 Hz simulation ticks at the requested pilot speed (1 to 12).
    #[arg(long, requires = "pilot_mode", value_parser = pilot_frame::parse_speed)]
    pilot_speed: Option<f64>,
    /// With --play and --join: the quest pilot follows the co-op host's player instead of
    /// playing a chain (pilot.rs, co-op follower): through doors, fighting what attacks it,
    /// and records where it falls behind. It ends when the host leaves. Both games log
    /// their quests' states (`coop-story:`) for `tools/smoke/pilot/coop_pair.py` to compare.
    #[arg(long, requires = "join", conflicts_with = "pilot")]
    pilot_follow: bool,
    /// Walking speed of --npc-travel NPCs, game units per second.
    #[arg(long, default_value_t = nav::WALK_SPEED)]
    npc_speed: f32,
    /// An NPC walks to a piece of furniture and uses it: "ACTOR=FURNITURE[:SECONDS]",
    /// the actor a placed reference (Editor ID or FormID), the furniture a reference
    /// FormID; with SECONDS it gets up again after that long on it (repeatable;
    /// docs/spec-notes/furniture.md).
    #[arg(long)]
    npc_sit: Vec<String>,
    /// The free camera follows the first --npc-travel or --npc-sit NPC, else the first
    /// --npc-packages NPC (through doors too).
    #[arg(long, conflicts_with = "play")]
    follow_npc: bool,
    /// With --play: the sky keeps the hour of --hour instead of following the game's
    /// clock (GameHour, which runs at the TimeScale global, 30).
    #[arg(long, requires = "play")]
    still_sky: bool,
    /// NPCs that live by their AI packages: placed actors (Editor ID or FormID, comma
    /// separated or repeated), or `all` for every actor and creature of the cells
    /// loaded around the camera, choose their package by the hour and walk to where it
    /// sends them (docs/design/actor-behaviour.md §5.4). Their clock starts at --hour
    /// and runs at --time-scale, or at --npc-timescale when the sky stands still. With
    /// --play the choice uses the game's own state (quests, scripts), and `all` is the
    /// default (see --no-npc-packages).
    #[arg(long, value_delimiter = ',')]
    npc_packages: Vec<String>,
    /// With --play: NPCs do not live by their AI packages; they stand where they are
    /// placed, as without --play.
    #[arg(long, requires = "play", conflicts_with = "npc_packages")]
    no_npc_packages: bool,
    /// Game seconds per second for --npc-packages when --time-scale is 0 (the game's
    /// TimeScale is 30).
    #[arg(long, default_value_t = 30.0, requires = "npc_packages")]
    npc_timescale: f32,
    /// NPCs and creatures may stand and walk inside each other (by default two that
    /// overlap are moved apart; fnv_ai::apart).
    #[arg(long)]
    actors_pass_through: bool,
    /// Draw the navmesh near the camera and the travellers' paths.
    #[arg(long)]
    show_navmesh: bool,
    /// Draw the loaded landscape's triangle edges over it (terrain_wireframe.rs; the
    /// settings page's Debug row Terrain wireframe).
    #[arg(long)]
    terrain_wireframe: bool,
    /// With --play: draw the developer markers of shots: a cross at each impact and a
    /// line from the muzzle along each hitscan shot (settings page: Developer).
    #[arg(long)]
    hit_markers: bool,
    /// With --play: god mode, the player takes no damage from hits and cannot be killed
    /// by them (settings page: Developer).
    #[arg(long)]
    god: bool,
    /// With --play: start a new game: in Doc Mitchell's house at the opening's start
    /// marker, with the opening quest VCG00 started (docs/design/layer5-play.md); --cell,
    /// --pos and --heading are ignored.
    #[arg(long, requires = "play")]
    new_game: bool,
    /// With --play: load a save (a name in NVForever's saves folder, or a path to a
    /// .nvfsave): start at its place and put its state back (nvf_play::save,
    /// docs/design/save-load.md); --cell, --pos, --heading, --pitch, --hour, --day, --weather
    /// and --world are taken from the save.
    #[arg(long, requires = "play", conflicts_with = "new_game")]
    load: Option<String>,
    /// With --play: open on the main menu (nvf_play::main_menu): Continue, New Game, Load
    /// Game, Settings, Quit over the plugins' loading screens. The game behind it is a new
    /// game, held until New Game.
    #[arg(long, requires = "play", conflicts_with_all = ["new_game", "load"])]
    menu: bool,
    /// With --menu: why the run before could not restore the save it was given, for the
    /// message box (a run that fails so starts this one, handoff.rs).
    #[arg(long, requires = "menu")]
    load_refused: Option<String>,
    /// Open the window with its outer top-left corner here on the desktop, "X,Y" in
    /// pixels (a new run taking over a load keeps the old window's place, handoff.rs).
    #[arg(long, value_parser = |s: &str| handoff::parse_at(s).ok_or("expected X,Y"))]
    window_at: Option<IVec2>,
    /// With --play: host a network Co-op lobby on this UDP port.
    #[arg(long, requires = "play", conflicts_with_all = ["join", "split", "split_p2"], value_parser = clap::value_parser!(u16).range(1..))]
    host: Option<u16>,
    /// With --play: join a Co-op lobby by code or address.
    #[arg(long, requires = "play", conflicts_with_all = ["split", "split_p2"])]
    join: Option<String>,
    /// Split screen (split.rs): once in the world, host a lobby for this PC only, take the
    /// top half of the screen and start player 2's game on the bottom half. A load restarts
    /// it with the same (handoff). Needs the Co-op switch, which this turns on for the run.
    #[arg(long, requires = "play", conflicts_with = "split_p2")]
    split: bool,
    /// Split screen: this game is player 2's, started by player 1's (`--split`); the
    /// session folder in player 1's home.
    #[arg(long, requires = "play")]
    split_p2: Option<std::path::PathBuf>,
    /// Maximise the window once it is shown.
    #[arg(long)]
    window_maximized: bool,
    /// With --play: a run taking over from one that loads a save or goes back to the main
    /// menu (handoff.rs): the window stays hidden until its loading screen is up, then
    /// this file is written for the old run to end.
    #[arg(long, requires = "play", hide = true)]
    handoff: Option<PathBuf>,
    /// With --play: close message boxes that ask nothing (an OK button only, such as the
    /// add-on packs' start-up boxes) as soon as a script shows them; boxes with a choice
    /// stay open. For testing; the box's text is still logged.
    #[arg(long, requires = "play")]
    no_messages: bool,
    /// With --play: do not play dialogue voice (lines still last as long as their sound;
    /// the log still names each file).
    #[arg(long)]
    no_voice: bool,
    /// With --play: no talk subtitles: the dialogue menu leaves out the response being
    /// said (the settings page's row `dialogue-subtitles`, #7519).
    #[arg(long)]
    no_dialogue_subtitles: bool,
    /// With --play: no overheard subtitles: lines said outside the player's conversation
    /// are heard, not drawn (the row `general-subtitles`, on by default, #7519, #7527).
    #[arg(long)]
    no_general_subtitles: bool,
    /// With --play: do not play sound effects (weapons, impacts, explosions, placed
    /// sounds and the cells' background loops).
    #[arg(long)]
    no_sound: bool,
    /// With --play: play world sounds dry, without the acoustic space's reverb (the
    /// settings page's Sound tab switch `reverb`, kept in the INI, wins).
    #[arg(long)]
    no_reverb: bool,
    /// With --play: muffle placed sounds behind walls, floors and closed doors (the
    /// settings page's Sound tab switch `sound-occlusion`, kept in the INI, wins).
    #[arg(long)]
    sound_occlusion: bool,
    /// With --play: dialogue voice volume, 1 = as recorded.
    #[arg(long, default_value_t = 1.0)]
    voice_volume: f32,
    /// With --play: do not play music (the log still names what would play).
    #[arg(long)]
    no_music: bool,
    /// With --play: music volume, 1 = as recorded less the records' decibels.
    #[arg(long, default_value_t = 1.0)]
    music_volume: f32,
    /// With --play: do not move a speaker's face from the line's `.lip` file
    /// (docs/spec-notes/lipsync.md).
    #[arg(long)]
    no_lip: bool,
    /// With --play: no blinking or eye movement on faces between lines
    /// (docs/spec-notes/lipsync.md §5.3).
    #[arg(long)]
    no_face_idle: bool,
    /// With --play: what an open menu holds (the dialogue screen, inventory, container,
    /// message boxes and the menus scripts open). "living": game logic only (scripts'
    /// game time, the game clock, physics, travelling NPCs, the player's movement), while
    /// animations, wind, water and sky go on. "original": the picture stands still too.
    /// The Esc pause menu always holds everything. --dialogue-pause is the old name.
    /// docs/design/dialogue.md, Pausing.
    #[arg(long, alias = "dialogue-pause", default_value = "living", value_parser = ["living", "original"], requires = "play")]
    menu_pause: String,
    /// In first person draw the player's own body too (seen looking down), not the arms
    /// alone as the original does; a switch of the settings page (player_body.rs).
    #[arg(long, requires = "play")]
    first_person_body: bool,
    /// Weapon Inertia: the first-person arms and weapon lag behind turns and steps, bob,
    /// breathe and recoil (view_sway.rs); on by default (the owner, 2026-11-30: the bob
    /// where the clips leave the arms still, #4682 and #4940, is this row's); given, a test
    /// run keeps it on over a saved choice (nvf_play::settings); a switch of the settings
    /// page.
    #[arg(long, requires = "play", conflicts_with = "no_weapon_sway")]
    weapon_sway: bool,
    /// Keep the first-person arms and weapon still while turning and moving: no sway or
    /// bob (view_sway.rs); a switch of the settings page.
    #[arg(long, requires = "play")]
    no_weapon_sway: bool,
    /// Camera Motion: in first person the view bobs with each step, breathes and jolts when
    /// hit (head_bob.rs); off unless given; a switch of the settings page.
    #[arg(long, requires = "play", conflicts_with = "no_head_bob")]
    head_bob: bool,
    /// No head bob in first person: the camera stays still while walking and running
    /// (head_bob.rs), the default; a switch of the settings page.
    #[arg(long, requires = "play")]
    no_head_bob: bool,
    /// Third-person body motion: in third person the body leans into its movement, trails
    /// it, turns its hips into a diagonal run and sways on quick turns, the camera trails a
    /// rise or a fall, bobs with the steps and sits lower indoors, and the head follows the
    /// view (third_motion.rs); off unless given (owner 2026-12-07, #6536); a switch of the settings
    /// page.
    #[arg(long, requires = "play", conflicts_with = "no_third_person_motion")]
    third_person_motion: bool,
    /// No third-person body motion: the body plays its clips alone and the camera follows
    /// the head (third_motion.rs), the default; a switch of the settings page.
    #[arg(long, requires = "play")]
    no_third_person_motion: bool,
    /// No advanced movement: none of the settings page's Advanced movement switches acts
    /// (inertia, eased crouch, smooth weapon animations, weapon sway, head bob, the breath,
    /// soft recoil, landing weight, hit jolt; nvf_play::inertia::MovementInertia::advanced),
    /// as in the original; the main switch of that section.
    #[arg(long, requires = "play")]
    no_advanced_movement: bool,
    /// Movement Inertia: speeding up, gliding to a stop, an eased crouch, landings that dip
    /// (nvf_play::inertia); off unless given; a switch of the settings page.
    #[arg(long, requires = "play", conflicts_with = "no_movement_inertia")]
    movement_inertia: bool,
    /// No movement inertia: full speed at once and an instant stop (nvf_play::inertia), the
    /// default; a switch of the settings page.
    #[arg(long, requires = "play")]
    no_movement_inertia: bool,
    /// Weapon Handling: drawing, putting away and aiming take longer by the weapon's weight
    /// and the attributes (nvf_play::inertia); off unless given; a switch of the settings page.
    #[arg(long, requires = "play", conflicts_with = "no_weapon_handling")]
    weapon_handling: bool,
    /// No Weapon Handling: drawing, putting away and aiming keep the game's own timing,
    /// whatever the weapon weighs (nvf_play::inertia), the default; a switch of the settings
    /// page.
    #[arg(long, requires = "play")]
    no_weapon_handling: bool,
    /// Animation Smoothing: the first-person clips ease in and settle softly
    /// (nvf_play::inertia); off unless given; a switch of the settings page.
    #[arg(long, requires = "play", conflicts_with = "no_animation_smoothing")]
    animation_smoothing: bool,
    /// No Animation Smoothing: the original's clips (nvf_play::inertia), the default; a
    /// switch of the settings page.
    #[arg(long, requires = "play")]
    no_animation_smoothing: bool,
    /// No Advanced Recoil: the whole kick of a shot stays, as in the original
    /// (nvf_play::inertia); a switch of the settings page (on by default).
    #[arg(long, requires = "play")]
    no_advanced_recoil: bool,
    /// Sprint: the Sprint control (a key the player binds; none by default) runs faster for AP
    /// (nvf_play::stance); off unless given; a switch of the settings page.
    #[arg(long, requires = "play", conflicts_with = "no_sprint")]
    sprint: bool,
    /// No Sprint: the Sprint control does nothing (nvf_play::stance), the default; a switch of
    /// the settings page.
    #[arg(long, requires = "play")]
    no_sprint: bool,
    /// Keep the first-person weapon up against walls and friendly actors close ahead
    /// (weapon_lower.rs); a switch of the settings page.
    #[arg(long, requires = "play")]
    no_weapon_lower: bool,
    /// Aim down the sights as the original does: the gun is not lined up with the eye
    /// (iron_sights.rs); a switch of the settings page.
    #[arg(long, requires = "play")]
    no_true_iron_sights: bool,
    /// 3D scopes: a scoped gun shows the zoomed world in its scope's lens instead of the
    /// full-screen picture (scope_view.rs, a test version); a switch of the settings page.
    #[arg(long, requires = "play")]
    scope_3d: bool,
    /// Do not turn actors' heads to the player and to NPCs near them (head_look.rs,
    /// docs/spec-notes/actors.md §12).
    #[arg(long)]
    no_head_tracking: bool,
    /// Do not put actors' feet on the ground under them (slopes, steps): the legs play
    /// the animation as it is (foot_ik.rs, docs/spec-notes/actors.md §13).
    #[arg(long)]
    no_foot_ik: bool,
    /// NPC diagonal movement: an NPC going at an angle while it faces its target turns its
    /// legs toward where it goes, the upper body staying on the target (npc_diagonal.rs);
    /// off unless given (owner 2026-12-08, #6536); a switch of the settings page.
    #[arg(long, conflicts_with = "no_npc_diagonal_movement")]
    npc_diagonal_movement: bool,
    /// No NPC diagonal movement (npc_diagonal.rs), the default; a switch of the settings
    /// page.
    #[arg(long)]
    no_npc_diagonal_movement: bool,
    /// Test aid without --play: the free camera stands in for the player, so actors near
    /// it look at it.
    #[arg(long, conflicts_with_all = ["play", "no_head_tracking"])]
    head_track_camera: bool,
    /// Test aid: every actor near the camera is told to look at this game position
    /// "x,y,z", the way a conversation or a script forces a head's target.
    #[arg(long, allow_hyphen_values = true, conflicts_with = "no_head_tracking")]
    head_track_point: Option<String>,
    /// With --play: in a conversation, do not turn the actor to the player nor the
    /// player's view to the actor (docs/design/dialogue-play.md §8).
    #[arg(long)]
    no_dialogue_look: bool,
    /// With --play: in a conversation, bring the view back onto the actor each time the
    /// choices appear (without the dialogue zoom, which keeps the view on the speaker).
    /// Off by default (owner decision 2026-10-10): only the opening turn happens and the
    /// view is the player's own for the rest of the conversation.
    #[arg(long)]
    dialogue_recentre: bool,
    /// Accepted for older command lines; not coming back is the default now.
    #[arg(long, hide = true)]
    no_dialogue_recentre: bool,
    /// With --play: in a conversation, do not narrow the view onto the speaker nor blur
    /// what is behind them (docs/design/dialogue-play.md §8.8).
    #[arg(long)]
    no_dialogue_zoom: bool,
    /// With --play: in a conversation's close-up the player may circle the speaker and pull
    /// back (the right mouse button with the mouse and the wheel, the right stick, Page Up /
    /// Page Down); the camera comes back onto the close-up when it ends. Off by default
    /// (#6623, docs/design/dialogue-play.md §8.9).
    #[arg(long)]
    dialogue_free_camera: bool,
}

impl Args {
    fn dialogue_look_settings(&self) -> nvf_play::dialogue_look::LookSettings {
        nvf_play::dialogue_look::LookSettings {
            enabled: !self.no_dialogue_look,
            recentre_on_choices: self.dialogue_recentre && !self.no_dialogue_recentre,
        }
    }

    /// The game's Data folder, settled at the start of `main` (setup.rs).
    fn data(&self) -> &std::path::Path {
        self.data.as_deref().expect("the game folder is settled before anything reads it")
    }

    fn opening_clock(&self, start_day: f32) -> Option<nvf_play::script::NewGameClock> {
        self.new_game.then_some(nvf_play::script::NewGameClock {
            hour: self.hour,
            days_passed: self.day.map(|_| start_day),
        })
    }

    fn start_clock(&self, hour: f32, days_passed: f32, rate: f64) -> residents::Clock {
        residents::Clock {
            hour: (!self.new_game).then_some(hour),
            days_passed: (!self.new_game).then_some(days_passed),
            rate,
        }
    }
}

#[derive(Component)]
struct Overlay;

fn parse_vec<const N: usize>(s: &str) -> Option<[f32; N]> {
    let v: Vec<f32> = s.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
    v.try_into().ok()
}

/// The distant LOD distances from the command line (lod.rs).
fn lod_settings(args: &Args) -> lod::LodSettings {
    lod::LodSettings {
        far: args.lod_distance.max(0.0),
        terrain_far: args.lod_terrain_distance.max(0.0),
        near: args.lod_near_distance.max(0.0),
        split: args.lod_split.max(0.0),
        trees: args.tree_distance.max(0.0),
    }
}

/// The generated-terrain job: parameters, cache folder (NVForever's home, never the game's
/// folder) and shared data (docs/design/generated-lod.md).
fn lodgen_job(args: &Args, world: &WorldData, game: &GameData) -> Result<lodgen::GenJob, String> {
    let (res, step) = (args.lodgen_res, args.lodgen_step);
    if !(16..=4096).contains(&res) || !res.is_power_of_two() {
        return Err(format!("--lodgen-res {res}: expected a power of two from 16 to 4096"));
    }
    if step == 0 || 32 % step != 0 {
        return Err(format!("--lodgen-step {step}: expected 1, 2, 4, 8, 16 or 32"));
    }
    let params = lodgen::GenParams { res, step, tile: args.terrain_tile };
    let world_name = world.index.worldspaces[&world.world].edid.clone().unwrap_or_default();
    let cache = fnv_install::EngineHome::user().map(|home| {
        let (key, manifest) = lodgen::cache_key(&params, &world_name, args.data(), &args.plugins);
        let dir = home.cache().join("lod").join(world_name.to_ascii_lowercase()).join(key);
        info!("generated LOD cache: {}", dir.display());
        lodgen::GenCache { dir, manifest, game: fnv_install::GameInstall::open(args.data()).ok() }
    });
    if cache.is_none() {
        warn!("no NVForever home folder: generated LOD is not cached");
    }
    Ok(lodgen::GenJob {
        lo: world.lo,
        schema: world.schema,
        index: world.index,
        world: world.world,
        data: game.clone(),
        params,
        cache,
        mips: Default::default(),
    })
}

/// Read the NVSD string files of the mounted data (loose or in an archive) for the plugins
/// of the load order and replace their records' text (`fnv_esm::nvsd`). Files are read in
/// path order, a later file's text for a field winning; a file that is not valid JSON is
/// skipped with a line. One line says what was applied.
fn apply_nvsd_strings(vfs: &fnv_vfs::Vfs, plugins: &mut [fnv_esm::Plugin]) {
    use fnv_esm::nvsd;
    let loaded: std::collections::HashSet<String> = plugins.iter().map(|p| p.name.to_ascii_lowercase()).collect();
    let files = vfs.paths(|p| nvsd::plugin_of_path(p).is_some_and(|pl| loaded.contains(pl)));
    if files.is_empty() {
        return;
    }
    let t0 = std::time::Instant::now();
    let mut tr = nvsd::Translations::default();
    let mut bad = 0;
    for path in &files {
        let Some(plugin) = nvsd::plugin_of_path(path) else { continue };
        let read = match vfs.read(path) {
            Some(Ok(bytes)) => String::from_utf8(bytes).map_err(|_| "not UTF-8 text".to_owned()),
            Some(Err(e)) => Err(e.to_string()),
            None => continue,
        };
        if let Err(e) = read.and_then(|text| tr.add_file(plugin, &text)) {
            eprintln!("warning: NVSD strings {path} skipped: {e}");
            bad += 1;
        }
    }
    let r = nvsd::apply(plugins, &tr);
    eprintln!(
        "NVSD strings: {} files ({bad} skipped), {} records, {} fields replaced, {} built-in settings added, {} not in their record, {} with no record, {} entries unread, {} with letters the code page lacks ({:.2} s)",
        files.len(),
        r.records,
        r.fields,
        r.added_settings,
        r.missing,
        r.no_record,
        tr.skipped_entries,
        r.unencodable,
        t0.elapsed().as_secs_f64()
    );
}

/// The archives that stop the start ([`fnv_vfs::Vfs::broken_archives`]): the run log's
/// one-line reason and the message box's text. None when every archive reads.
fn damaged_archives(broken: &[(String, String)]) -> Option<(String, String)> {
    if broken.is_empty() {
        return None;
    }
    const ADVICE: &str = "Reinstall or remove the mod the archive came with (for the game's own archives, verify the game files in Steam), then start NVForever again.";
    let list: Vec<String> = broken.iter().map(|(name, why)| format!("{name}: {why}")).collect();
    let why = format!("damaged archive, the game will not start: {}. {ADVICE}", list.join("; "));
    let (what, are) = if broken.len() == 1 { ("an archive", "is") } else { ("archives", "are") };
    let items: Vec<String> = list.iter().map(|l| format!("\u{2022} {l}")).collect();
    let text = format!("NVForever cannot start: {what} it would load {are} damaged.\n\n{}\n\n{ADVICE}", items.join("\n"));
    Some((why, text))
}

/// Which archives the game reads, lowest precedence first (mods' archives follow their
/// plugins; loose files override them all).
/// A weapon's mod-combination models that no archive or folder holds are forgotten, so
/// that combination draws the weapon's plain model, held, holstered and in first person
/// (`fnv_actor::records::Weapon::forget_missing_mod_models`, #6087); one warning each.
/// A dropped weapon is checked where it is drawn (`nvf_play::dropped::drawn_mods`).
/// Before that, a combination model that is a ground object is held as the file without
/// `GO` where one is shipped (`fnv_actor::records::held_mod_model`, #6040: the Flamer's
/// Expanded Fuel Tanks); a dropped weapon keeps the ground object.
fn forget_missing_mod_models(data: Res<GameData>, world: Option<ResMut<actors::ActorWorld>>) {
    let Some(mut world) = world else { return };
    for (id, go, held) in world.actors.hold_ground_object_mod_models(|p| data.vfs.exists(p)) {
        info!("weapon {id}: its mods' model {go} is a ground object; held as {held} (#6040)");
    }
    for (id, path) in world.actors.forget_missing_mod_models(|p| data.vfs.exists(p)) {
        warn!("weapon {id}: its mods' model {path} is in no archive or folder; that combination draws the plain model (#6087)");
    }
}

fn report_archives(data: Res<GameData>, world: Res<WorldData>) {
    info!("archives: {}", data.vfs.archives().collect::<Vec<_>>().join(", "));
    // How many files each base archive lists, so a log shows a rewritten one (#7951).
    let counts: Vec<String> = fnv_vfs::archive_list().iter().filter_map(|n| Some(format!("{n} {}", data.vfs.archive_file_count(n)?))).collect();
    info!("base archive files: {}", counts.join(", "));
    // Read before the log was up: said now. A broken mod's files are skipped, not fatal.
    for (name, why) in data.vfs.skipped() {
        warn!("skipped {name}: cannot be read: {why}");
    }
    for d in &world.dropped_plugins {
        warn!("{d}");
    }
}

/// Arguments that choose a world or a mode. A command line with none of them is the game
/// on its main menu (`with_default_mode`); with any of them it means what it did before.
const MODE_ARGS: [&str; 26] = [
    "--play", "--explore", "--menu", "--new-game", "--load", "--handoff", "--cell", "--pos", "--world", "--screenshot", "--frame-json",
    "--timelapse", "--time-scale", "--auto-fly", "--npc-travel", "--npc-sit", "--npc-packages", "--follow-npc", "--head-track-camera",
    "--actor-walk-test", "--actor-turn-test", "--actor-weapon-test", "--show-navmesh", "--benchmark", "--benchmark-compare",
    "--benchmark-sweep",
];

/// The command line (program name first) with `--play --menu` added when none of its
/// arguments chooses a world or a mode (`MODE_ARGS`, as `--flag value` or `--flag=value`).
fn with_default_mode(mut args: Vec<String>) -> Vec<String> {
    let chosen = args.iter().skip(1).any(|a| MODE_ARGS.contains(&a.split('=').next().unwrap_or(a)));
    if !chosen {
        args.extend(["--play".to_string(), "--menu".to_string()]);
    }
    args
}

#[cfg(any(target_os = "android", test))]
fn android_startup_line(mut extra: Vec<String>) -> Vec<String> {
    if extra.is_empty() {
        extra.extend(["--play", "--menu", "--android-player-start"].map(String::from));
    }
    extra.insert(0, "nvforever".into());
    extra
}

/// `--esm-schema` and `--nif-schema` from beside the program (the release archive:
/// `schemas/fnv`, `schemas/nif` next to the executable) when the command line does not
/// name them and they are there; the build's checkout otherwise (the options' defaults).
fn with_schemas_beside(mut args: Vec<String>, dir: &std::path::Path) -> Vec<String> {
    for (flag, rel) in [("--esm-schema", "schemas/fnv"), ("--nif-schema", "schemas/nif")] {
        let given = args.iter().skip(1).any(|a| a.split('=').next() == Some(flag));
        let path = dir.join(rel);
        if !given && path.is_dir() {
            args.extend([flag.to_string(), path.display().to_string()]);
        }
    }
    args
}

/// The command line this run acts on (`with_default_mode`, `with_schemas_beside`); a run
/// taking over a load starts from it (handoff.rs).
static COMMAND_LINE: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();

/// This run's arguments after the program name, as acted on (`COMMAND_LINE`).
fn command_line() -> Vec<String> {
    let mut line = COMMAND_LINE.get().map_or_else(|| std::env::args().skip(1).collect(), |a| a[1..].to_vec());
    // Split screen turned on or off since the start goes with a load's new run (split.rs).
    split::with_split_arg(&mut line);
    line
}

/// Bevy's task pools. Test aid `NVF_PLAY_TEST_ASYNC_THREADS=<n>` sets the async compute
/// pool's size, which is 25 % of the cores and 1 to 4 threads otherwise [documented:
/// bevy_app 0.20.1 `task_pool_plugin.rs`], to compare with a smaller machine's. Pipelines
/// compile there; the game's file reads have a pool of their own, with an aid of its own
/// (`nvf_assets::read_pool`).
/// Bevy's task pools: its defaults, with a thread budget only when the game was put on
/// the largest L3 domain (`placed`, cpu_placement.rs); `None` leaves the defaults as they are.
fn task_pools(placed: Option<usize>) -> TaskPoolPlugin {
    let mut task_pool_options = bevy::app::TaskPoolOptions::default();
    if let Some(n) = placed {
        task_pool_options.max_total_threads = n;
    }
    if let Some(n) = std::env::var("NVF_PLAY_TEST_ASYNC_THREADS").ok().and_then(|v| v.parse::<usize>().ok()) {
        task_pool_options.async_compute.min_threads = n;
        task_pool_options.async_compute.max_threads = n;
        info!("test aid NVF_PLAY_TEST_ASYNC_THREADS: {n}");
    }
    TaskPoolPlugin { task_pool_options }
}

/// `--frame-generation`'s value (`frame_gen::FrameGenKind::parse`).
fn parse_frame_generation(value: &str) -> Result<frame_gen::FrameGenKind, String> {
    frame_gen::FrameGenKind::parse(value).ok_or_else(|| format!("{value:?} is none of fsr, dlss, off"))
}

fn parse_smoothing(value: &str) -> Result<nvf_play::smooth_terrain::Smoothing, String> {
    nvf_play::smooth_terrain::Smoothing::parse(value).ok_or_else(|| format!("{value:?} is none of off, 2x2, 4x4, 4x4-near"))
}

/// Every allocation goes through crash.rs's allocator, which logs a failed one (#2755).
#[global_allocator]
static ALLOCATOR: crash::SaysWhenEmpty = crash::SaysWhenEmpty;

/// The Mod Organizer 2 folders this run reads, for the reports' redaction (#3152): the
/// `--mo2` instance (or the one that started this process) with its mods and overwrite
/// folders.
fn report_mo2_folders(args: &Args) -> Vec<(std::path::PathBuf, &'static str)> {
    let Some(instance) = args.mo2.clone().or_else(fnv_install::mo2::instance_dir) else { return Vec::new() };
    let layout = fnv_install::mo2::Layout::open(&instance, args.profile.as_deref()).ok();
    reports::mo2_folders(&instance, layout.as_ref())
}

/// Start the engine from the desktop command line.
///
/// The process ends through [`exit_now`] (the `nvforever` bin), not with this value: on Linux
/// the C runtime's exit path is the driver's teardown, which faults (#3065, #1825).
pub fn run() -> AppExit {
    // The opt-in mimalloc build's purge delay (crash.rs); nothing in a default build.
    crash::tune_allocator();
    // [design] iOS has no desktop folder picker. The user's own game files are copied
    // into Documents/Game; settings and saves stay outside that read-only input tree.
    #[cfg(target_os = "ios")]
    if let Some(home) = std::env::var_os("HOME").map(std::path::PathBuf::from) {
        if std::env::var_os("NVFOREVER_DATA").is_none() {
            std::env::set_var("NVFOREVER_DATA", home.join("Documents/Game/Data"));
        }
        if std::env::var_os("NVFOREVER_HOME").is_none() {
            std::env::set_var("NVFOREVER_HOME", home.join("Library/Application Support/NVForever"));
        }
    }
    // Started as this run's exit watcher (exit_watch.rs): wait for the game's process, no game.
    if exit_watch::run_if_watcher() {
        return AppExit::Success;
    }
    run_with_args(std::env::args().collect())
}

#[cfg(target_os = "android")]
/// Android entry point, called after Bevy has installed the NativeActivity handle.
pub fn run_android() {
    match android::prepare() {
        Ok(args) => {
            let exit = run_with_args(args);
            android::stopped(if exit == AppExit::Success { "" } else { "The engine stopped. Check the NVForever log for details." });
        }
        Err(e) => { eprintln!("Android startup failed: {e}"); android::stopped(&e); }
    }
}

fn register_codemod_devtools(app: &mut App, dev_cfg: codemod_devtools::CodemodDevToolsConfig) {
    let bridge3g = app
        .world()
        .get_resource::<nvf_play::codemod_p3g::Phase3gBridge>()
        .cloned()
        .unwrap_or_default();
    bridge3g.set_dev_mode(dev_cfg.dev_mode);
    app.insert_resource(bridge3g);
    if dev_cfg.dev_mode {
        app.add_plugins(codemod_devtools::CodemodDevToolsPlugin { config: dev_cfg });
    }
}

fn run_with_args(line: Vec<String>) -> AppExit {
    let launched = std::time::Instant::now();
    let mut line = with_default_mode(line);
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf)) {
        line = with_schemas_beside(line, &dir);
        let functions = dir.join("schemas").join("script").join("functions.json");
        if std::env::var_os("NVF_PLAY_SCRIPT_FUNCTIONS").is_none() && functions.is_file() {
            // Before any thread starts; read by the script engines (nvf_play::script, residents.rs).
            std::env::set_var("NVF_PLAY_SCRIPT_FUNCTIONS", &functions);
        }
    }
    let parsed = Args::try_parse_from(&line);
    // Even help, version and parse errors need their standard streams before printing.
    #[cfg(windows)]
    launch_console::init(parsed.as_ref().is_ok_and(|args| args.console));
    let mut args = parsed.unwrap_or_else(|error| error.exit());
    let pilot_batch = match args.pilot_batch.as_deref().map(|path| pilot::batch::Manifest::read(path, args.pilot_known.as_deref())).transpose() {
        Ok(manifest) => manifest,
        Err(why) => {
            eprintln!("pilot batch: {why}");
            return AppExit::error();
        }
    };
    let reuse_pilot = pilot_batch.is_some();
    if let Some(manifest) = &pilot_batch {
        args.load = Some(manifest.start_save.to_string_lossy().into_owned());
    }
    if std::env::var_os("NVF_GAMECONTROLLERDB_FILE").is_none() {
        if let Some(db) = setup::user_controller_db() {
            // Before any thread starts; read by vendored gilrs (`MappingDb::add_env_mappings`).
            std::env::set_var("NVF_GAMECONTROLLERDB_FILE", &db);
            eprintln!("setup: controller mappings from {}", db.display());
        }
    }
    if !args.benchmark_compare.is_empty() {
        return benchmark::exit_status(benchmark::compare(&args.benchmark_compare));
    }
    // The settings sweep's driver; its engine process is a benchmark job (`--benchmark-job`).
    // Its options without it are refused here too: with no mode on the line the default mode's
    // `--play` makes clap drop their `requires`.
    if args.benchmark_sweep.is_none() && (args.benchmark_sweep_plan || args.benchmark_sweep_baseline.is_some() || !args.benchmark_sweep_rows.is_empty()) {
        return benchmark::exit_status(Err("--benchmark-sweep-plan, --benchmark-sweep-baseline and --benchmark-sweep-rows need --benchmark-sweep".into()));
    }
    if args.benchmark_sweep.is_some() && !args.benchmark_job {
        return benchmark::exit_status(benchmark::sweep::run(&args, &line));
    }
    let mut benchmark = match (args.benchmark.as_deref(), args.benchmark_job) {
        (Some(selection), false) => return benchmark::exit_status(benchmark::run(&args, selection, &line)),
        (Some(_), true) => match benchmark::Job::receive(&mut args) {
            Ok(job) => Some(job),
            Err(e) => return benchmark::exit_status(Err(e)),
        },
        _ => None,
    };
    let benchmarking = benchmark.is_some();
    let stock_benchmark = benchmark.as_ref().is_some_and(benchmark::Job::builtin);
    let ttw_benchmark = benchmark.as_ref().is_some_and(benchmark::Job::ttw);
    let synthetic_benchmark = benchmark.as_ref().is_some_and(benchmark::Job::synthetic);
    // `--benchmark-settings stored`: the renderer's settings rows and their stored values, as in
    // the game (settings.rs `register_for_benchmark`).
    let stored_benchmark = benchmark.as_ref().is_some_and(benchmark::Job::stored_settings);
    // `--benchmark-quality`: the same rows with no INI, the quality preset over them
    // (settings.rs `register_for_benchmark_quality`, benchmark `apply_quality`).
    let quality_benchmark = benchmark.as_ref().is_some_and(|job| job.quality().is_some());
    // Whether those rows take the INI's values: not for a settings sweep from a fresh
    // install's (`--benchmark-sweep-baseline defaults`), which registers them only.
    let benchmark_reads_ini = benchmark.as_ref().is_some_and(benchmark::Job::reads_ini);
    let _ = COMMAND_LINE.set(line);
    // Taking over a load: tell the old run at once that this run takes part (#1903).
    let handoff_marked = args.handoff.as_deref().map(handoff::mark_started);
    // On a processor with L3 domains of different sizes, the game's threads on the largest
    // (cpu_placement.rs): before any thread pool or other thread starts, so all of them
    // start there. Logged once the log is up.
    let mut cpu_placed = cpu_placement::place(args.cpu_cache_placement);
    // Rayon's global pool (the load-time data building) with the same budget, before its
    // first use (#3148).
    cpu_placed.size_rayon();
    if args.explore {
        eprintln!("explore: the free-camera explorer (--explore)");
    }
    let developer_data = args.data.is_some();
    let (code_page_named, cjk_font_path) = match setup::text_code_page() {
        Ok((c, named, cjk_font_path)) => {
            if c != fnv_util::text::CodePage::default() {
                eprintln!("setup: game text read as {c}");
            }
            fnv_util::text::set_code_page(c);
            (named, cjk_font_path)
        }
        Err(e) => {
            eprintln!("error: {e}");
            return AppExit::error();
        }
    };
    // The languages of NVForever's own words (#1443): beside the program, in the home.
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf));
    let home = fnv_install::EngineHome::default_root();
    for problem in fnv_util::words::load(&fnv_util::words::dirs(exe_dir.as_deref(), home.as_deref())) {
        eprintln!("warning: language file skipped: {problem}");
    }
    // The game's folder: `--data`, NVForever.ini or asked for; its files checked (setup.rs).
    let install = match setup::game_install(args.data.as_deref(), benchmarking) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("error: {e}");
            return AppExit::error();
        }
    };
    args.data = Some(install.data.clone());
    setup::install_fonts(&install, cjk_font_path);
    // Every `fnv_install::guard_write` from here on refuses writes into this install,
    // also where the writer has none at hand (saves, test aids; #994).
    fnv_install::remember_game(&install);
    let default_plugins = args.plugins.iter().map(String::as_str).eq(MASTERS);
    // A Mod Organizer 2 instance named on the command line (#1526): its selected (or
    // `--profile`) profile's mods layer over Data and its plugins load, with MO2 closed.
    let mo2 = match &args.mo2 {
        Some(instance) => match fnv_install::mo2::Layout::open(instance, args.profile.as_deref()) {
            Ok(l) => {
                eprintln!("setup: Mod Organizer 2 instance: {} profile {} ({} mod folder(s))", l.mods.display(), l.profile_name(), l.mod_roots().len());
                Some(l)
            }
            Err(e) => {
                eprintln!("error: {e}");
                return AppExit::error();
            }
        },
        None => None,
    };
    // `--mo2` phase 2b: the profile's own saves and INI files. MO2's `settings.ini` keeps
    // `LocalSaves` (saves in `<profile>/saves`, which MO2 maps over the game's own folder)
    // and `LocalSettings` (the profile's copies of `Fallout.ini`/`FalloutPrefs.ini`);
    // `initweaks.ini` holds the enabled mods' INI tweaks above them
    // (docs/spec-notes/mod-organizer-profile.md).
    let saves_dir = mo2.as_ref().and_then(|l| l.saves_dir());
    if let Some(l) = &mo2 {
        let inis = l.ini_texts();
        if inis.is_empty() {
            eprintln!("settings: the Mod Organizer 2 profile keeps no INI files; NVForever's own settings are used");
        } else {
            let names: Vec<String> = inis.iter().map(|(p, _)| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect();
            eprintln!("settings: INI text from the Mod Organizer 2 profile, lowest precedence first: {}", names.join(", "));
            // The extender's INI functions read it (`nvf_play::script::set_ini_texts`).
            nvf_play::script::set_ini_texts(inis.into_iter().map(|(_, t)| t).collect());
        }
        match &saves_dir {
            Some(d) => eprintln!("saves: --load reads the Mod Organizer 2 profile's own folder ({}); NVForever's saves go to its own folder", d.display()),
            None => eprintln!("saves: the profile keeps no local saves; --load uses NVForever's saves folder"),
        }
    }
    if let Some(l) = &mo2 {
        let (archives, listed) = match l.profile_archives() {
            Some((list, _)) => {
                let unlisted: Vec<String> = l.mod_archives().into_iter().filter(|a| !list.iter().any(|n| n.eq_ignore_ascii_case(a))).collect();
                (unlisted, true)
            }
            None => (l.mod_archives(), false),
        };
        if !archives.is_empty() {
            let shown: Vec<&str> = archives.iter().take(5).map(String::as_str).collect();
            eprintln!(
                "warning: {} mod archive(s) {} (#1526): {}{}",
                archives.len(),
                if listed { "are not ticked in the profile's archive list, so not mounted" } else { "cannot be mounted: the profile names no archive list" },
                shown.join(", "),
                if archives.len() > shown.len() { ", …" } else { "" }
            );
        }
    }
    // A player's start (no --data, no --plugins): the home's own plugins.txt (setup.rs).
    // Developer and smoke runs keep the fixed masters below, whatever the list says.
    // Under --mo2 the profile's list takes the home list's place (docs/mod-organizer-2.md).
    if let (true, Some(l)) = (default_plugins, mo2.as_ref()) {
        match l.profile_plugins() {
            Ok(p) if !p.is_empty() => {
                eprintln!("setup: plugins from the Mod Organizer 2 profile ({})", l.profile.display());
                args.plugins = p;
            }
            Ok(_) => eprintln!("warning: the Mod Organizer 2 profile has no active plugins; loading the masters only"),
            Err(e) => {
                eprintln!("error: {e}");
                return AppExit::error();
            }
        }
    } else if default_plugins && (!developer_data || ttw_benchmark) {
        match setup::plugin_list(&install) {
            Ok(p) => args.plugins = p,
            Err(e) => {
                eprintln!("error: {e}");
                return AppExit::error();
            }
        }
    } else if default_plugins {
        // Without --plugins: the DLC masters that are there (all of them are optional).
        let addons = install.addon_masters();
        args.plugins.retain(|p| p == MASTERS[0] || addons.contains(&p.as_str()));
        if addons.len() < MASTERS.len() - 1 {
            eprintln!("setup: playing without the add-ons not installed; masters: {}", args.plugins.join(", "));
        }
    }
    if let Some(exit) = benchmark.as_ref().and_then(|job| job.skip_if_missing_ttw(&args.plugins)) {
        return exit;
    }
    // The run log and crash reports in NVForever's home (crash.rs).
    crash::install(args.data(), args.handoff.is_some());
    let pre_window_start = std::time::Instant::now();
    let mut pre_window = start_times::PreWindowTimes::default();
    reports::decide(developer_data, args.handoff.is_some());
    let fail = |e: String| {
        eprintln!("error: {e}");
        crash::early_exit(&e);
        AppExit::error()
    };
    // The plugins, opened: a broken mod's plugin (and any that need it) is left out with
    // a warning, and the rest of the start uses the list without it (world.rs).
    // The mods folders: with --mo2, an MO2 profile's mods from the highest priority down
    // with its overwrite folder first (#1526), as on main; otherwise NVForever's own mods
    // folder, whose enabled folders are the layers below.
    // A start from Mod Organizer 2 (its virtual file system already shows its mods in Data)
    // uses none of the launcher's mod folders, as --mo2 does, unless --mod-layer names some
    // (#6738).
    let mo2_start = mo2.is_none() && fnv_install::mo2::usvfs_loaded();
    let launcher_mods = setup::launcher_mods_used(mo2_start, !args.mod_layers.is_empty());
    let mods: Vec<PathBuf> = match &mo2 {
        Some(l) => {
            let mut roots = l.mod_roots();
            roots.reverse();
            roots
        }
        None if stock_benchmark || !launcher_mods => Vec::new(),
        None => fnv_install::EngineHome::user().map(|h| h.mods()).into_iter().collect(),
    };
    // Test aid (reflections, #2981): the PBR reflection field's generated sets written into a
    // fresh folder of this run under an explicit NVFOREVER_HOME, every file created new, then
    // mounted over every other loose layer for this run only, so the mount has authored sets
    // (nvf_assets pbr_field/reflect.rs `seed_mount_pack`). No mods folder is written.
    let mount_pack: Option<PathBuf> = if !stock_benchmark && nvf_assets::mount_pack_requested() {
        match nvf_assets::seed_mount_pack() {
            Ok((dir, n)) => {
                eprintln!("pbr mount pack: {n} generated files written under {} (this run's own folder, mounted over every other loose layer)", dir.display());
                Some(dir)
            }
            Err(e) => {
                eprintln!("pbr mount pack: FAIL {e}");
                None
            }
        }
    } else {
        None
    };
    // Without --mo2, the enabled mod folders are layers over Data, lowest priority first: the
    // launcher passes them as --mod-layer (it reads mod-order.txt; the game does not). With
    // none, every mod folder is a layer in name order. Plugins come from the same layers,
    // highest first, then one left loose at the top of the mods folder, then Data, so a
    // turned-off folder's plugin is not opened and the list order picks between two copies.
    let t0 = std::time::Instant::now();
    let mods_dir = mods.first().cloned().unwrap_or_default();
    let launcher_layers: Vec<PathBuf> = if mo2.is_some() {
        Vec::new()
    } else if !args.mod_layers.is_empty() {
        args.mod_layers.clone()
    } else if mods_dir.is_dir() {
        fnv_install::plugins::mod_folder_layers(&mods_dir)
    } else {
        Vec::new()
    };
    if mo2.is_none() && !stock_benchmark {
        eprintln!("{}", setup::launcher_mods_line(launcher_mods, mo2_start, !args.mod_layers.is_empty(), launcher_layers.len()));
    }
    let mut opened = if stock_benchmark {
        world::open_plugins(&args.plugins, |n| fnv_install::plugins::plugin_path_in(args.data(), &[], n))
    } else if mo2.is_some() {
        world::open_plugins(&args.plugins, |n| fnv_install::plugins::plugin_path_in(args.data(), &mods, n))
    } else {
        let layered = fnv_install::plugins::layered_plugin_files(&launcher_layers, mods_dir.is_dir().then_some(mods_dir.as_path()));
        let link_into = mods_dir.is_dir().then_some(mods_dir.as_path());
        world::open_plugins(&args.plugins, |n| fnv_install::plugins::plugin_path_layered(args.data(), &layered, link_into, n))
    };
    pre_window.plugins = t0.elapsed().as_secs_f64();
    args.plugins = opened.plugins.iter().map(|p| p.name.clone()).collect();
    if let Some(exit) = benchmark.as_ref().and_then(|job| job.skip_if_missing_ttw(&args.plugins)) {
        return exit;
    }
    // Co-op's lobbies compare load orders by their hash (coop/connect.rs), without a store
    // edition's own record-less files (coop/edition.rs, #8026): a plugin holds no records
    // when it has nothing but its header.
    coop::set_load_order(&opened.plugins.iter().map(|p| coop::LoadOrderEntry { name: p.name.clone(), record_less: p.nodes.len() <= 1 }).collect::<Vec<_>>());
    // No setting names the code page: the plugins' own text says it, else the language
    // Steam installed the game in (a translation mod on an English install keeps its
    // Cyrillic text) (#1443).
    let steam = setup::steam_language(args.data());
    if !code_page_named && !setup::guess_code_page(&opened.plugins) {
        if let Some((page, _)) = steam {
            setup::use_code_page(page);
        }
    }
    // NVForever's own words in the language Steam installed the game in or of the game's
    // text, when a file of it was read (#1948); a `language=` in NVForever.ini still wins.
    setup::follow_text_language(steam);
    // `--load`: the save's place decides where the world starts (its worldspace before
    // the world is opened); its body waits for the scripts (nvf_play::save). It is read
    // in full now, remapped to the plugins opened and checked as the restore will
    // (nvf_play::save::read_for_load): a save that cannot be loaded opens the main menu
    // instead, and the player is told why once the window is up [owner 2026-11-01, #1357]
    // (`handoff::LoadFailed`). So does a run a failed restore started (`--load-refused`).
    let mut load_failed = args.load_refused.clone();
    if let Some(why) = &load_failed {
        eprintln!("load: {why}; opening the main menu");
    }
    let pending = match args.load.clone() {
        Some(name) => {
            let t0 = std::time::Instant::now();
            let res = start_from_save(&name, &opened, &mut args, saves_dir.as_deref());
            pre_window.save = Some(t0.elapsed().as_secs_f64());
            match res {
                Ok(p) => Some(p),
                Err(why) => {
                    if reuse_pilot {
                        eprintln!("pilot batch: {why}");
                        return AppExit::error();
                    }
                    eprintln!("load: {why}; opening the main menu");
                    load_failed = Some(why);
                    args.load = None;
                    args.menu = true;
                    None
                }
            }
        }
        None => None,
    };
    // NVForever.ini's `[Archive] SArchiveList`, in place of the shipped base list (#1142).
    // Under `--mo2` the profile's list decides instead (below), so the INI's is not read at
    // all: the VFS takes one list per run, and setting this one first would drop the
    // profile's without a word (owner report 2026-11-18).
    if mo2.is_none() && !stock_benchmark {
        if let Some((list, from)) = nvf_play::game_start::archive_list_for_run() {
            if fnv_vfs::set_archive_list(list.clone()).is_ok() {
                if std::env::var(fnv_vfs::ARCHIVE_ORDER_ENV).is_ok_and(|v| !v.trim().is_empty()) {
                    eprintln!("vfs: SArchiveList from {from} not used: {} sets the whole order", fnv_vfs::ARCHIVE_ORDER_ENV);
                } else {
                    eprintln!("vfs: SArchiveList from {from}: {}", list.join(", "));
                    // A name not in Data (a typo) is left out of the order: say so.
                    let present: Vec<String> = std::fs::read_dir(args.data())
                        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_ascii_lowercase()).collect())
                        .unwrap_or_default();
                    for a in list.iter().filter(|a| !present.contains(&a.to_ascii_lowercase())) {
                        eprintln!("vfs: warning: SArchiveList names {a}, which is not in {}: left out", args.data().display());
                    }
                }
            }
        }
    }
    // `--mo2`: the profile's own archive list (archives.txt, or its fallout.ini's
    // SArchiveList) takes NVForever.ini's place, as MO2's Archives tab sets the game's list
    // (#1526 phase 2).
    if let Some(l) = &mo2 {
        match l.profile_archives() {
            Some((_, from)) if std::env::var(fnv_vfs::ARCHIVE_ORDER_ENV).is_ok_and(|v| !v.trim().is_empty()) => {
                eprintln!("vfs: the Mod Organizer 2 profile's archive list from {} not used: {} sets the whole order", from.display(), fnv_vfs::ARCHIVE_ORDER_ENV);
            }
            Some((list, from)) => {
                if fnv_vfs::set_archive_list(list.clone()).is_ok() {
                    eprintln!("vfs: archive list from the Mod Organizer 2 profile ({})", from.display());
                    for a in fnv_vfs::DEFAULT_ARCHIVE_LIST.iter().filter(|a| !list.iter().any(|n| n.eq_ignore_ascii_case(a))) {
                        eprintln!("vfs: warning: the profile's archive list leaves out {a}; its files will be missing");
                    }
                }
            }
            None => {
                if nvf_play::game_start::archive_list_for_run().is_some() {
                    eprintln!("setup: the Mod Organizer 2 profile names no archive list; NVForever.ini's SArchiveList is not used under --mo2, so the shipped default is used");
                } else {
                    eprintln!("setup: the Mod Organizer 2 profile names no archive list; using the shipped default");
                }
            }
        }
    }
    // Test aid (terrain parallax, #3322): a generated height-only set for every landscape
    // texture the load order names, written into a fresh folder of this run under an explicit
    // NVFOREVER_HOME, every file created new, then mounted over every other loose layer for
    // this run only (nvf_assets pbr_field/ground.rs `seed_ground_pack`, terrain.rs
    // `ground_pack_diffuses`). No mods folder is written.
    let ground_pack: Option<PathBuf> = if let Some(kind) = (!stock_benchmark).then(nvf_assets::ground_pack_requested).flatten() {
        match terrain::ground_pack_diffuses(&opened.plugins, &args.esm_schema).and_then(|d| nvf_assets::seed_ground_pack(kind, &d)) {
            Ok((dir, sets, files)) => {
                eprintln!("pbr ground pack: {sets} height-only sets for the landscape textures ({files} generated files, depth {}) written under {} (this run's own folder, mounted over every other loose layer)", nvf_assets::GROUND_DEPTH, dir.display());
                match kind {
                    nvf_assets::GroundPack::Heights => {}
                    nvf_assets::GroundPack::Alpha => eprintln!("pbr ground pack: and a diffuse for each, one flat colour with a checkerboard alpha, and a flat normal map"),
                    nvf_assets::GroundPack::AlphaHeight => eprintln!("pbr ground pack: no sets; a diffuse for each landscape texture with the height map in its alpha, and a flat normal map"),
                }
                Some(dir)
            }
            Err(e) => {
                eprintln!("pbr ground pack: FAIL {e}");
                None
            }
        }
    } else {
        None
    };
    // The test aids' folders, the last highest.
    let overs: Vec<PathBuf> = mount_pack.into_iter().chain(ground_pack).collect();
    // `--mo2` is unchanged: that instance's folders, read only. Otherwise the enabled
    // mod folders are layers over Data. Loose files and archives in Data are still read.
    // The test aids' folders (the reflection mount pack, the ground pack), when asked for,
    // are the highest loose layers.
    let t0 = std::time::Instant::now();
    let game = match &mo2 {
        None if stock_benchmark => {
            let vfs = fnv_vfs::Vfs::open_base_archives(args.data());
            fnv_nif::Schema::load_dir(&args.nif_schema)
                .map(|schema| GameData::new(std::sync::Arc::new(vfs), std::sync::Arc::new(schema)))
                .map_err(|e| e.to_string())
        }
        Some(l) => {
            // The test aids' folders as the highest layers, for this run only.
            let mut roots = l.mod_roots();
            roots.extend(overs.iter().cloned());
            GameData::open_for_plugins_layered(args.data(), &roots, &args.plugins, &args.nif_schema)
        }
        None => {
            let mut layers = launcher_layers.clone();
            layers.extend(overs.iter().cloned());
            GameData::open_launcher_mods(args.data(), &mods_dir, &layers, &args.plugins, &args.nif_schema)
        }
    };
    pre_window.archives = t0.elapsed().as_secs_f64();
    let game = match game {
        Ok(g) => g,
        Err(e) => return fail(e),
    };
    // What a mod manager (Vortex) left in Data that changes what loads, in plain words
    // (#7951): a base archive replaced by a mod's copy, a linked one, plugins Vortex
    // deployed that NVForever's own load order has off. Read only.
    if !stock_benchmark {
        let setup = fnv_vfs::data_setup::DataSetup::inspect(args.data(), &fnv_vfs::archive_list(), &args.plugins);
        for (warning, line) in setup.report() {
            eprintln!("vfs: {}{line}", if warning { "warning: " } else { "" });
        }
    }
    // A damaged archive stops the start (owner 2026-10-25): the player is told which one
    // and why, and no save or world loads with its assets missing. A file inside a
    // readable archive that fails later is only that file's error.
    if let Some((why, text)) = damaged_archives(game.vfs.broken_archives()) {
        crash::tell_player_at_start(&text, args.handoff.is_some());
        return fail(why);
    }
    // Test aid NVF_PLAY_TEST_START_FOS: start where an original game's save stands (only
    // read; fos_start.rs).
    let fos_start = match std::env::var_os("NVF_PLAY_TEST_START_FOS").filter(|v| !v.is_empty()) {
        Some(p) => match fos_start::read(std::path::Path::new(&p), &args.plugins) {
            Ok(s) => Some(s),
            Err(e) => return fail(format!("NVF_PLAY_TEST_START_FOS {}: {e}", std::path::Path::new(&p).display())),
        },
        None => None,
    };
    // NVSD string files (`Strings/<plugin>.<TYPE>.json`, a translation made for the String
    // Distributor plugin): their text replaces the records' own before the world is built,
    // in the code page chosen above (fnv_esm::nvsd, docs/spec-notes/nvsd-strings.md).
    apply_nvsd_strings(&game.vfs, &mut opened.plugins);
    let bos_sources: Vec<(String, String)> = game
        .vfs
        .paths(|p| p.starts_with("baseobjectswapper\\") && p.ends_with(".ini"))
        .into_iter()
        .filter_map(|p| {
            let bytes = game.vfs.read(&p)?.ok()?;
            Some((p, String::from_utf8_lossy(&bytes).into_owned()))
        })
        .collect();
    let hnvse_merge_region_lists = game
        .vfs
        .read("nvse\\plugins\\hnvse.ini")
        .and_then(Result::ok)
        .is_some_and(|bytes| fnv_world::audio::parse_hnvse_merge_region_lists(&String::from_utf8_lossy(&bytes)));
    let t0 = std::time::Instant::now();
    let seed = args.weather_seed.unwrap_or(sky::DEFAULT_WEATHER_SEED);
    let mut world = match WorldData::open(&args.esm_schema, opened, &args.world, bos_sources, hnvse_merge_region_lists, benchmarking.then_some(seed)) {
        Ok(w) => w,
        // A scene-folder scene whose worldspace the load order lacks is skipped, not a failed
        // run (benchmark `Job::skip`, #5088).
        Err(e) if e.starts_with("no worldspace ") && benchmark.as_ref().is_some_and(benchmark::Job::skips_data_errors) => {
            return benchmark.as_ref().map_or_else(AppExit::error, |job| job.skip(&e));
        }
        Err(e) => return fail(e),
    };
    pre_window.index = t0.elapsed().as_secs_f64();
    if let Some(s) = fos_start {
        if world.index.worldspaces.contains_key(&s.at) {
            world.set_world(s.at);
            args.world = format!("0x{:08X}", s.at);
        } else if world.index.cells.get(&s.at).is_some_and(|c| c.world.is_none()) {
            args.cell = format!("0x{:08X}", s.at);
        } else {
            return fail(format!("NVF_PLAY_TEST_START_FOS: {:08X} is neither a worldspace nor an interior cell", s.at));
        }
        args.pos = Some(format!("{},{},{}", s.feet[0], s.feet[1], s.feet[2] + nvf_play::player::EYE_HEIGHT));
        args.eye_height = 0.0;
        args.heading = s.heading_deg;
        // The log is not up yet: straight to the output.
        eprintln!("test aid NVF_PLAY_TEST_START_FOS: start at {:08X}, feet {:?}, heading {:.1}", s.at, s.feet, s.heading_deg);
    }

    // The main menu stands over a new game, held until New Game is chosen.
    if args.menu {
        args.new_game = true;
    }
    // A new game starts at the opening's marker (nvf-play).
    if args.new_game {
        match nvf_play::script::new_game_start(world.lo, world.schema, world.index) {
            Ok(s) => {
                info!("new game: interior {:08X}, feet {:?}, heading {:.0}", s.interior, s.feet, s.heading_deg);
                args.cell = format!("0x{:08X}", s.interior);
                args.pos = Some(format!("{},{},{}", s.feet[0], s.feet[1], s.feet[2] + nvf_play::player::EYE_HEIGHT));
                args.heading = s.heading_deg;
                args.eye_height = 0.0;
            }
            Err(e) => return fail(format!("--new-game: {e}")),
        }
    }
    // Interior mode when --cell names an interior cell.
    let interior = world.index.cell_by_name(&args.cell).filter(|c| c.world.is_none()).map(|c| c.form_id);
    if let Some(job) = &benchmark {
        if let Err(e) = job.validate_world(&mut world) {
            // A scene-folder scene the load order cannot run: skipped (#5088).
            if job.skips_data_errors() {
                return job.skip(&e);
            }
            return fail(e);
        }
    }
    // Start position (game space).
    let start = match args.pos.as_deref() {
        Some(p) => match parse_vec::<3>(p) {
            Some(v) => Vec3::from_array(v) + Vec3::Z * args.eye_height,
            None => return fail(format!("--pos {p}: expected x,y,z")),
        },
        None if interior.is_some() => {
            // The middle of the cell's references, a little above.
            let ps: Vec<Vec3> = world.index.cells[&interior.unwrap()]
                .refs
                .iter()
                .filter_map(|&r| fnv_world::placed::placement(world.lo, world.schema, r))
                .map(|p| Vec3::from_array(p.position))
                .collect();
            let n = ps.len().max(1) as f32;
            ps.iter().copied().sum::<Vec3>() / n + Vec3::Z * 150.0
        }
        None => {
            let grid = match parse_vec::<2>(&args.cell) {
                Some([x, y]) => (x as i32, y as i32),
                None => match world.index.cell_by_name(&args.cell).and_then(|c| c.grid) {
                    Some(g) => g,
                    None => return fail(format!("no exterior cell {}", args.cell)),
                },
            };
            // A provisional camera seed 400 units over the stored centre vertex: the
            // player is grounded later on the run's surface (`nvf_play::smooth_terrain`,
            // fixed after the settings are read), at most its bound from this [design, #2149].
            let ground = world
                .grid_cell(grid)
                .and_then(|c| c.land)
                .and_then(|l| load_land(world.lo, world.schema, l, LandParts::HEIGHTS))
                .and_then(|l| l.heights)
                .map_or(0.0, |h| h[(SIDE / 2) * SIDE + SIDE / 2]);
            let s = fnv_world::CELL_SIZE;
            Vec3::new((grid.0 as f32 + 0.5) * s, (grid.1 as f32 + 0.5) * s, ground + 400.0)
        }
    };
    // A start worldspace without a usable climate (a broken mod) takes another's sky
    // (sky.rs `fallback`); travel keeps the previous sky instead (worldspace.rs).
    let sky_hour = args.hour.unwrap_or(12.0);
    let mut sky_state = match sky::SkyState::new(&world, args.weather.as_deref(), args.start_weather.as_deref(), sky_hour, seed) {
        Ok(s) => s,
        Err(e) => match sky::SkyState::fallback(&world, args.weather.as_deref(), args.start_weather.as_deref(), sky_hour, seed) {
            Ok(s) => {
                // The log is not up yet: straight to the output.
                eprintln!("warning: sky of the start worldspace: {e}; another worldspace's climate instead");
                s
            }
            Err(_) => return fail(e),
        },
    };
    sky_state.load_plugin_inis(&game.vfs);
    sky_state.shadows = shadow_rate::sun_shadows_start(args.sun_shadows.is_some(), args.play, args.no_sun_shadows) && args.shadow_distance > 0.0;
    let performance_shadows = args.sun_shadows == Some(shadow_rate::SunShadowMode::Performance);
    if performance_shadows {
        sky_state.shadow_layout = sky::CascadeLayout::Performance;
    }
    if args.shadow_distance > 0.0 {
        sky_state.shadow_distance = args.shadow_distance;
    }
    sky_state.grade = !args.no_grade;
    let mut screen_modifiers = imagespace::ScreenModifiers::default();
    for arg in &args.imod {
        match imagespace::parse_forced(&world, arg) {
            Ok(f) => screen_modifiers.forced.push(f),
            Err(e) => return fail(e),
        }
    }
    let death_imod = match args.death_imod.as_deref().map(|m| fnv_world::image_modifier::find_image_modifier(world.lo, world.schema, m).ok_or(m)) {
        Some(Err(m)) => return fail(format!("--death-imod {m}: no image space modifier {m}")),
        Some(Ok(f)) => Some(f),
        None => None,
    };
    sky_state.time_scale = args.time_scale.max(0.0);
    let (start_day, sky_day) = start_days(args.day, args.sky_day, sky::find_global(&world, "GameDaysPassed"));
    sky_state.days_passed = sky_day;
    if let Some(dir) = &args.timelapse {
        if let Err(e) = fnv_install::guard_write(dir, None) {
            return fail(format!("--timelapse {}: {e}", dir.display()));
        }
    }
    for (flag, path) in [("--screenshot", &args.screenshot), ("--frame-json", &args.frame_json)] {
        if let Some(Err(e)) = path.as_deref().map(|p| fnv_install::guard_write(p, None)) {
            return fail(format!("{flag}: {e}"));
        }
    }
    if let Some(dir) = &args.timelapse {
        if let Err(e) = std::fs::create_dir_all(dir) {
            return fail(format!("--timelapse {}: {e}", dir.display()));
        }
    }
    if let Some(id) = interior {
        sky_state.interior = world::effective_cell_lighting(&world, None, id);
        sky_state.interior_grade = sky::SkyState::cell_grade(world.lo, world.schema, id);
    }
    if let Some(f) = args.fog.as_deref() {
        match parse_vec::<2>(f) {
            Some([n, fa]) => sky_state.fog_override = Some((n, fa)),
            None => return fail(format!("--fog {f}: expected near,far")),
        }
    }
    let msaa = match args.msaa {
        1 => Msaa::Off,
        2 => Msaa::Sample2,
        4 => Msaa::Sample4,
        8 => Msaa::Sample8,
        n => return fail(format!("--msaa {n}: expected 1, 2, 4 or 8")),
    };
    let Some(grass_light) = parse_vec::<2>(&args.grass_light) else {
        return fail(format!("--grass-light {}: expected ambient,sun", args.grass_light));
    };
    let Some([w, h]) = args.size.split_once('x').and_then(|(w, h)| Some([w.parse::<u32>().ok()?, h.parse::<u32>().ok()?])) else {
        return fail(format!("--size {}: expected WxH", args.size));
    };

    if let Some(dir) = args.screenshot.as_deref().and_then(|p| p.parent()).filter(|d| !d.as_os_str().is_empty()) {
        if let Err(e) = std::fs::create_dir_all(dir) {
            return fail(format!("{}: {e}", dir.display()));
        }
    }
    let mut play = args.play.then_some(nvf_play::PlayData {
        lo: world.lo,
        schema: world.schema,
        index: world.index,
        world: world.world,
        interior,
        eye: start.to_array(),
        heading_deg: args.heading,
        pitch_deg: args.pitch,
        auto_walk: args.auto_walk,
        start_at_cell_spot: args.pos.is_none(),
        packages: false,
    });
    // Also for an interior start: LOD stays off inside and is switched on at the door out
    // (world::travel), with generated terrain for the start worldspace. Also with
    // --no-lod: the settings page can switch distant LOD on.
    let t0 = std::time::Instant::now();
    let lodgen = if args.no_lodgen {
        None
    } else {
        match lodgen_job(&args, &world, &game) {
            Ok(job) => Some(lod::GenState::new(job, args.lodgen_radius.max(0))),
            Err(e) => return fail(e),
        }
    };
    let lod_origin = lod::grid_origin(&game, &world);
    pre_window.lod = t0.elapsed().as_secs_f64();
    let actors_t0 = (!args.no_actors).then(std::time::Instant::now);
    let actor_world = (!args.no_actors).then(|| {
        let race_merge = if play.is_some() {
            let stored = |key: &str| settings::stored_at_start(key).and_then(|v| nvf_play::settings::parse_switch(&v)).unwrap_or(false);
            fnv_actor::RaceHairEyeMerge {
                merge_overrides: stored("tweak-merge-race-hairs-and-eyes"),
                share_playable: stored("tweak-share-playable-hairs-and-eyes"),
            }
        } else {
            fnv_actor::RaceHairEyeMerge::default()
        };
        let mut a = actors::ActorWorld::build_with_race_merge(world.lo, world.schema, race_merge);
        a.facegen_enabled = !args.no_facegen;
        a.race_facegen = !args.no_race_facegen;
        a.show_disabled = args.show_disabled_actors;
        a.pose = args.actor_pose;
        a.pose_time = args.actor_pose_time;
        a.walk_test = args.actor_walk_test.map(|speed| actors::WalkTestArgs { speed, radius: args.actor_walk_test_radius, center: start });
        a.weapon_mode = args.actor_weapons;
        a.weapon_test = args.actor_weapon_test;
        if a.walk_test.is_some() && a.pose == actors::ActorPose::Bind {
            warn!("--actor-walk-test needs --actor-pose idle; actors stay in the bind pose");
        }
        a
    });
    // The character creator's choices and sliders (nvf_play::creator), in play; it says
    // what it has once the log is up.
    let mut creator_data = actor_world
        .as_ref()
        .filter(|_| play.is_some())
        .map(|a| nvf_play::creator::CreatorData(std::sync::Arc::new(fnv_actor::creator::Creator::build(&a.actors, |p| game.read(p)))));
    if let Some(t0) = actors_t0 {
        pre_window.actors = Some(t0.elapsed().as_secs_f64());
    }
    let open_doors = args.open_doors;
    // What the overlay system and the settings page go by.
    args.no_overlay |= args.frame_json.is_some() || (args.play && !args.overlay);
    if args.follow_npc && args.npc_travel.is_empty() && args.npc_sit.is_empty() && args.npc_packages.is_empty() {
        return fail("--follow-npc needs --npc-travel, --npc-sit or --npc-packages".to_string());
    }
    // In play mode every actor of the loaded cells lives by its packages unless told
    // otherwise; the actor test aids pose the cell streamer's actors, so they keep them.
    let mut npc_packages = args.npc_packages.clone();
    let actor_test_aids = args.actor_pose != actors::ActorPose::Idle
        || args.actor_pose_time.is_some()
        || args.actor_walk_test.is_some()
        || args.actor_turn_test.is_some()
        || args.actor_weapon_test.is_some();
    if args.play
        && npc_packages.is_empty()
        && !args.no_npc_packages
        && !args.no_actors
        && !actor_test_aids
        && args.npc_travel.is_empty()
        && args.npc_sit.is_empty()
    {
        npc_packages.push("all".to_string());
    }
    if let Some(p) = play.as_mut() {
        p.packages = !npc_packages.is_empty();
    }
    // Game hours per second: the sky's rate when it runs, else the NPCs' own.
    let rate = if sky_state.time_scale > 0.0 { sky_state.time_scale as f64 } else { args.npc_timescale.max(0.0) as f64 / 3600.0 };
    let resident_clock = args.start_clock(sky_state.hour, start_day, rate);
    let mut residents = if npc_packages.is_empty() {
        None
    } else {
        let t0 = std::time::Instant::now();
        let built = match residents::Residents::build(&world, &npc_packages, resident_clock, args.npc_speed, args.play) {
            Ok(mut r) => {
                r.set_keep_apart(!args.actors_pass_through);
                Some(r)
            }
            Err(e) => return fail(e),
        };
        pre_window.residents = Some(t0.elapsed().as_secs_f64());
        built
    };
    // Furniture: used by the player in play mode and by --npc-sit travellers.
    let mut trips = args.npc_travel.clone();
    let furnishings = if args.play || !args.npc_sit.is_empty() || residents.is_some() {
        let t0 = std::time::Instant::now();
        let built = match furniture::Furnishings::build(&world, &game, &args.npc_sit, trips.len()) {
            Ok((mut f, sit_trips)) => {
                trips.extend(sit_trips);
                if let Some(r) = residents.as_mut() {
                    r.set_furniture_facts(std::sync::Arc::new(f.asset_facts(&game)));
                }
                Some(f)
            }
            Err(e) => return fail(e),
        };
        pre_window.furniture = Some(t0.elapsed().as_secs_f64());
        built
    } else {
        None
    };
    let nav_state = if trips.is_empty() && !args.show_navmesh && residents.is_none() {
        None
    } else if args.split_p2.is_some() && trips.is_empty() && !args.show_navmesh {
        // Split screen's player 2: a co-op guest whose actors the host walks (nav.rs).
        Some(nav::NavState::without_graph())
    } else {
        let t0 = std::time::Instant::now();
        let built = match nav::NavState::build(&world, &trips, args.npc_speed, args.npc_ledges, args.show_navmesh, args.follow_npc && (!trips.is_empty() || residents.is_some())) {
            Ok(n) => Some(n),
            Err(e) => return fail(e),
        };
        pre_window.nav = Some(t0.elapsed().as_secs_f64());
        built
    };
    let mut graphics = match &args.graphics_only {
        Some(keys) => match graphics::Graphics::only(keys) {
            Ok(g) => g,
            Err(e) => return fail(e),
        },
        None => graphics::Graphics::preset(graphics_preset(&args)),
    };
    if let Some(job) = &mut benchmark {
        job.apply_graphics(&mut graphics);
    }
    // The requested upscaler: the command line's (upscaler.rs `command_line_choice`).
    let requested_upscaler = match upscaler::command_line_choice(args.fsr, args.upscaler, args.upscaler_quality) {
        Ok(choice) => choice,
        Err(e) => return fail(e),
    };
    graphics.upscaler = requested_upscaler;
    graphics.dlss_model = args.dlss_model.unwrap_or_default();
    if let Some(level) = args.ambient_occlusion {
        graphics.ambient_occlusion = true;
        graphics.ambient_occlusion_level = level;
    }
    let frame_times = match (args.log_frame_times, args.graphics_cycle.as_deref()) {
        (None, _) => None,
        (Some(every), cycle) => {
            let cycle = match cycle.map(graphics::FrameTimes::parse_cycle).transpose() {
                Ok(c) => c.unwrap_or_default(),
                Err(e) => return fail(e),
            };
            if let Some(first) = cycle.first() {
                graphics = first.graphics;
            }
            Some(graphics::FrameTimes { every, cycle })
        }
    };
    // A handoff's new run: the old run ends before this one's GPU device opens
    // (handoff.rs).
    if let Some(file) = args.handoff.as_deref() {
        handoff::before_gpu(file);
    }
    let pilot_speed = args.pilot_speed.filter(|speed| *speed > 1.0);
    let pace_pilot = pilot_speed.is_some() || args.pilot_low_render;
    let frame_pace = frame_pace::FramePace {
        sync: if args.log_frame_times.is_none() && !benchmarking && !pace_pilot {
            frame_pace::DisplaySync::Vsync
        } else {
            frame_pace::DisplaySync::Off
        },
        cap: args.frame_cap.unwrap_or(if pace_pilot { pilot_frame::FRAME_CAP } else { 0 }),
    };
    let mut app = App::new();
    if reuse_pilot {
        app.insert_resource(pilot::batch::StartSky::new(sky_state.clone()));
    }
    if let Some(saved) = pending.as_ref().and_then(|p| p.body.engine.extra.get(sky::SAVE_HOOK.key)) {
        sky_state.restore_saved(saved);
    }
    // A command for an entity that is gone is logged, not fatal (stray_commands.rs).
    app.set_error_handler(stray_commands::handler);
    #[cfg(target_os = "android")]
    {
        app.insert_resource(bevy::winit::WinitSettings::mobile());
        app.add_plugins((touch::TouchControlsPlugin, android_controller::AndroidControllersPlugin::native(), android_loading::AndroidLoadingPlugin, android_render_diagnostics::AndroidRenderDiagnosticsPlugin, android_render_admission::AndroidRenderAdmissionPlugin));
    }
    // NVF_FIXED_FRAME_TIME_MS=<ms>: every frame moves the clocks on by that much, whatever the
    // real frame took (Bevy's `TimeUpdateStrategy::ManualDuration`, set before Bevy's time
    // plugin, which keeps it), so the test aids reach the same view on the same frame in every
    // run: renderer changes compared frame by frame (docs/design/fsr-upscaling.md, "Mip
    // bias"). A diagnostic, not a setting.
    if let Some(ms) = std::env::var("NVF_FIXED_FRAME_TIME_MS").ok().and_then(|v| v.trim().parse::<f64>().ok()).filter(|ms| ms.is_finite() && *ms > 0.0) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(ms / 1000.0)));
        app.add_systems(Startup, move || info!("fixed frame time: every frame {ms} ms (NVF_FIXED_FRAME_TIME_MS)"));
    }
    // Asks for VK_AMD_anti_lag or VK_NV_low_latency2 when Bevy creates the device: before
    // DefaultPlugins (anti_lag.rs, nv_low_latency.rs).
    app.add_plugins(anti_lag::AntiLagInitPlugin);
    app.add_plugins(frame_warp::FrameWarpInitPlugin);
    // The upscaler this run starts with, before the renderer exists: Streamline must be loaded
    // and initialised before the Vulkan instance is made (dlss/, #2198), so the settings' INI is
    // read here by the rows' own rules and precedence, as `apply_stored` applies them at
    // PostStartup (settings.rs `upscaler_after_ini`). The DLSS loader runs for a DLSS choice or
    // when NVIDIA's four files are in the DLSS folder, so every later switch is live; the test
    // aid NVF_DLSS_PRELOAD=1 runs it always, =0 only for DLSS (upscaler.rs, "Start").
    // Whether the landscape is smoothed (#2149): the command line's state, before any cell
    // loads; with --play the INI may change it at PostStartup (nvf_play::settings
    // `fix_smooth_terrain`), still before the first cell.
    nvf_play::smooth_terrain::set_setting(if args.no_smooth_terrain { nvf_play::smooth_terrain::Smoothing::Off } else { args.smooth_terrain.unwrap_or(nvf_play::smooth_terrain::Smoothing::DEFAULT) });
    nvf_play::smooth_terrain::fix();
    // The switches the renderer's start-time rows weigh against the INI: a --play run's, or a
    // benchmark's with stored settings (which then reads the INI as a --play run does); `None`:
    // no settings rows, the INI is not read.
    if benchmark_reads_ini {
        settings::read_ini_in_benchmark();
    }
    // The play mode's settings: a `--play` run's, never a benchmark's (a battle scene runs the
    // play mode in a benchmark process, #5421: it registers and reads as the other benchmark
    // processes do, and never writes the player's NVForever.ini).
    let play_settings = play.is_some() && !benchmarking;
    let start_given = if play_settings {
        Some(settings::given_switches(&args, &command_line()))
    } else {
        benchmark_reads_ini.then(|| settings::benchmark_given(&args, &command_line()))
    };
    // Authored materials (#2981): the run's state, fixed before the first material is made
    // (the command line's, then the INI's saved row by its precedence), so cached models
    // never mix the two; the page's row changes the next start's.
    let authored = settings::authored_after_ini(graphics.authored_materials, start_given.as_ref());
    nvf_assets::authored::set_enabled(authored);
    // Physical PBR lighting (graphics-enhanced.md §3.25): the run's state by the same rule,
    // fixed before the first shader hook and material; the page's row changes the next start's.
    // With or without a material pack (settings.rs `physical_pbr_start`); the start line says
    // which, the pack looked for only when the run asks for Physical lighting.
    let (physical_pbr, physical_words) = settings::physical_pbr_start(settings::physical_pbr_asked(graphics.physical_pbr, start_given.as_ref()), || game.has_material_pack());
    nvf_assets::authored::set_physical_pbr(physical_pbr);
    let sss = settings::sss_after_ini(graphics.subsurface_scattering, start_given.as_ref());
    nvf_assets::authored::set_sss_enabled(sss);
    // The Texture size row (#3780), before any texture is loaded: read once at the start.
    let mip_skip = texture_size::wanted(start_given.is_some());
    nvf_assets::texture::set_mip_skip(mip_skip);
    app.add_systems(Startup, move || info!("texture size: {}", texture_size::describe(mip_skip)));
    // The screen-space skin pass's developer aid (`NVF_SSSS=0`, only in a build with the aids).
    nvf_assets::authored::set_screen_sss_off(nvf_assets::authored::screen_sss_env_off(dev_aids::var(nvf_assets::authored::SCREEN_SSS_ENV).as_deref()));
    // The additive shapes' check of the frame copy they read (`NVF_ADD_DISPLAY=copy|linear`,
    // #6248; only in a build with the aids), fixed before the first pipeline.
    let add_display_aid = nvf_assets::nif_material::AddDisplayAid::parse(dev_aids::var(nvf_assets::nif_material::ADD_DISPLAY_ENV).as_deref());
    nvf_assets::nif_material::set_add_display_aid(add_display_aid);
    if add_display_aid != nvf_assets::nif_material::AddDisplayAid::Off {
        app.add_systems(Startup, move || info!("additive shapes: developer aid {}={add_display_aid:?}", nvf_assets::nif_material::ADD_DISPLAY_ENV));
    }
    app.add_systems(Startup, move || info!("subsurface scattering: {}", if !sss { "off" } else if nvf_assets::authored::sss_enabled() { "on" } else { "off (needs Physical lighting)" }));
    app.add_systems(Startup, move || info!("physical PBR: {physical_words}"));
    // The ray-traced lighting rows (rt_settings.rs, #3009): the run's choice by the same rule,
    // fixed before the bounce light and the RT effects are added (in play only) and
    // before the lighting hooks are installed; the page's rows change the next start's.
    let rt = rt_settings::decide(&graphics, play.is_some().then(|| settings::given_switches(&args, &command_line())).as_ref());
    rt_settings::set(rt);
    app.add_systems(Startup, move || info!("ray-traced lighting: {}", rt.words()));
    app.add_systems(Startup, move || info!("authored materials: {}", if authored { "on (sets under textures\\pbr\\ are used where a pack has them)" } else { "off (setting)" }));
    // Reflections on authored materials (#2981): the run's state by the same rule, fixed
    // before the first NIF pipeline (the opt-in def and the metallic factor); the world
    // camera's cube is made later, only where the mount has authored sets
    // (reflection_sky.rs). Under Physical lighting the state also says who has the world
    // views' environment map, the reflection cube or the sky's image-based light, so there it
    // is on only where the mount has an authored set with an `_orm`, a reader of the cube
    // (reflection_sky.rs `run_switch`, the predicate its `decide` asks too; #5131).
    // The mount's set index is then built here, before the log is set up, so its line is
    // logged at the start in its place.
    // The row is a list since #6035 (Off, Sky and room, Scene: graphics-enhanced.md §8.9);
    // every rule below that asks for it on takes Sky and room and Scene alike.
    let reflection_choice = settings::reflections_after_ini(graphics.reflections(), start_given.as_ref());
    let reflections = reflection_choice != graphics::Reflections::Off;
    let mut index_line = None;
    let reflection_run = reflection_sky::run_switch(reflections, authored, physical_pbr, || {
        index_line = Some(game.pbr_index().summary());
        nvf_assets::authored::mount_has_reflecting_sets(&game)
    });
    nvf_assets::reflection_cube::set_enabled(reflection_run);
    // Screen-space reflections (#6151, surface_buffer/reflect.rs): the run's row by the same rule,
    // fixed before the surface buffer's plugin is added; they run only where the world camera gets
    // a cube (the reflections above on and an authored set with an `_orm` in the mount: without
    // one the NIF main pass marks nothing to reflect).
    let ssr_row = settings::screen_space_reflections_after_ini(graphics.screen_space_reflections, start_given.as_ref());
    let ssr_cube = ssr_row && reflection_run && nvf_assets::authored::mount_has_reflecting_sets(&game);
    surface_buffer::reflect::set_run(ssr_row, ssr_cube);
    app.add_systems(Startup, move || info!("{}", surface_buffer::reflect::start_line(ssr_row, ssr_cube)));
    if let Some(line) = index_line {
        app.add_systems(Startup, move || info!("{line}"));
    }
    // Under Physical lighting the line says which of the two has the environment map: the cube
    // only once the reflection gate goes in (lights.rs logs it; physical_ibl.rs logs the
    // sky's light when it reaches a camera).
    app.add_systems(Startup, move || {
        info!(
            "authored reflections: {}",
            match (reflections, authored) {
                (true, true) if physical_pbr && reflection_run => "on (authored materials reflect the world camera's cube; under Physical lighting every surface keeps the sky's diffuse image-based light and the rest reflect the sky's diffuse cube)",
                (true, true) if physical_pbr => "on, but no authored set in the mount reads a cube (Physical lighting: the sky's image-based light reaches every surface)",
                (true, true) => "on (authored materials reflect the world camera's cube where the mount has authored sets)",
                (true, false) => "off (Authored materials is off)",
                _ => "off (setting)",
            }
        )
    });
    // The row's Scene (#6035, scene_cube.rs): the world camera's cube captured from the
    // scene, fixed at the start with the row; it needs Authored materials too, and under
    // Physical lighting it is not added (the materials reflect the synthetic cube there, as
    // with Sky and room). Otherwise nothing of it is added; a start that asked for it says
    // why in one line. The developer aid NVF_PLAY_DEBUG_SCENE_CUBE overrides the row.
    let scene_row = reflection_choice == graphics::Reflections::Scene;
    let scene_aid = dev_aids::var(scene_cube::ENV);
    let scene_mode = scene_cube::run_mode(scene_row, reflections, authored, physical_pbr, scene_aid.as_deref());
    // Only with the capture installed is the bound capture's room left without a room probe
    // (the capture serves it, reflection_sky.rs `wanted_probes`); otherwise every near room keeps one.
    app.add_plugins(reflection_sky::ReflectionSkyPlugin { row: reflections, authored, scene: scene_mode.is_some() });
    // The start's line names the choice in effect: the row's Scene, or the row's choice the
    // developer aid overrides.
    let scene_source = scene_aid.as_ref().map_or_else(
        || format!("the {} choice of Reflections on authored materials", reflection_choice.name()),
        |v| format!("{}={v} over the {} choice of Reflections on authored materials", scene_cube::ENV, reflection_choice.name()),
    );
    if let Some(why) = scene_cube::off_reason(scene_row, reflections, authored, physical_pbr, scene_aid.as_deref()) {
        app.add_systems(Startup, move || info!("scene cube: off ({why})"));
    }
    scene_cube::install(&mut app, scene_mode, &scene_source);
    // The developer aid NVF_PLAY_DEBUG_ENV_LIGHT_LOG=1 (env_light_log.rs, #6467): one line per
    // change of the world camera's environment sources, each source's light up, toward the
    // horizon and down in one unit; only in a build with the aids, and nothing is added without it.
    #[cfg(any(test, debug_assertions, feature = "dev-aids"))]
    env_light_log::install(&mut app, scene_mode.is_some());
    let start_upscaler = {
        let ini = start_given.as_ref().and_then(|_| settings::settings_text_at_start()).map(|text| settings::UpscalerIni::read(&text));
        settings::upscaler_after_ini(graphics.upscaler, ini.as_ref(), start_given.as_ref())
    };
    let startup = upscaler::UpscalerStartup::new(start_upscaler, std::env::var_os(upscaler::PRELOAD_ENV).as_deref(), upscaler::platform_supports_dlss(), dlss::bundle_present);
    app.insert_resource(startup);
    app.add_systems(Startup, move || info!("upscaler: {}", startup.describe()));
    // A Windows build under Wine or Proton says so (#3493).
    if let Some(v) = wine::version() {
        app.add_systems(Startup, move || info!("{}", wine::describe(&v)));
    }
    // The Frame generation choice this run starts with, by the row's rule (command line, then the
    // INI): DLSS Frame Generation stays loaded from the start only for a DLSS choice (dlss/). A
    // benchmark draws none, with stored settings too (`play` only).
    let start_frame_generation = {
        let given = play_settings.then(|| settings::given_switches(&args, &command_line()));
        let ini = given.as_ref().and_then(|_| settings::settings_text_at_start());
        settings::frame_generation_after_ini(args.frame_generation.unwrap_or_default(), ini.as_deref(), given.as_ref())
    };
    dlss::set_frame_generation_at_start(start_frame_generation == frame_gen::FrameGenKind::Dlss);
    // The GPU row (#6636): decided before the DLSS loader (which pins no GPU over the
    // player's) and the renderer (which is asked for it, gpu_choice.rs).
    gpu_choice::at_start(play_settings || benchmark_reads_ini);
    if startup.loads_streamline() {
        app.add_plugins(dlss::DlssInitPlugin);
    }
    let default_plugins = DefaultPlugins
        .set(task_pools(cpu_placed.pool_threads))
        // Bevy's own renderer plugin, with the GPU the DLSS loader checked asked for by
        // name when it pinned one (dlss/ "Adapter pin"); otherwise `RenderPlugin::default()`.
        .set(dlss::render_plugin(benchmarking))
        .set(ImagePlugin {
            default_sampler: ImageSamplerDescriptor {
                address_mode_u: ImageAddressMode::Repeat,
                address_mode_v: ImageAddressMode::Repeat,
                anisotropy_clamp: if graphics.anisotropic { 16 } else { 1 },
                ..ImageSamplerDescriptor::linear()
            },
        })
        // Sound goes through nvf_play::audio_out, which follows the output device.
        .disable::<bevy::audio::AudioPlugin>()
        // Parts of Bevy the game never uses: sprites and 2D text (their layout,
        // bounds and picking), world serialization, Bevy's own animation (actors are
        // posed by nvf_play's clips), the clipboard and the UI widgets (the menus are
        // bevy_ui nodes with their own controls). Each adds systems that run every
        // frame (#1381). Kept: the sprite renderer, whose resources bevy_ui_render
        // reads, and glTF and scenes, as PbrPlugin registers a glTF extension.
        .disable::<bevy::sprite::SpritePlugin>()
        .disable::<bevy::world_serialization::WorldSerializationPlugin>()
        .disable::<bevy::animation::AnimationPlugin>()
        .disable::<bevy::clipboard::ClipboardPlugin>()
        .disable::<bevy::ui_widgets::ButtonPlugin>()
        .disable::<bevy::ui_widgets::CheckboxPlugin>()
        .disable::<bevy::ui_widgets::TextInputPlugin>()
        .disable::<bevy::ui_widgets::ListBoxPlugin>()
        .disable::<bevy::ui_widgets::MenuPlugin>()
        .disable::<bevy::ui_widgets::DialogPlugin>()
        .disable::<bevy::ui_widgets::ModalDialogPlugin>()
        .disable::<bevy::ui_widgets::popover::PopoverPlugin>()
        .disable::<bevy::ui_widgets::RadioGroupPlugin>()
        .disable::<bevy::ui_widgets::ScrollAreaPlugin>()
        .disable::<bevy::ui_widgets::ScrollbarPlugin>()
        .disable::<bevy::ui_widgets::SliderPlugin>()
        .disable::<bevy::ui_widgets::TabPlugin>()
        .disable::<bevy::mesh::MeshPlugin>()
        .add_before::<bevy::pbr::PbrPlugin>(mesh_asset_sync::MeshAssetSyncPlugin)
        .disable::<bevy::input_focus::pointer_focus::PointerFocusPlugin>()
        // The console's lines go to the run log too (crash.rs).
        .set(bevy::log::LogPlugin { custom_layer: crash::file_layer, fmt_layer: crash::console_layer, filter: profile::log_filter(reports::log_filter()), ..default() })
        // A handoff's wait before the GPU device, logged before the renderer opens it.
        .add_after::<bevy::log::LogPlugin>(handoff::BeforeGpuLogPlugin)
        .set(WindowPlugin {
            // Desktop screenshots use exact pixels; Android and iPad UI follow the display
            // density (iPad: its native Retina scale for the full drawable).
            primary_window: Some(Window {
                title: "NVForever".into(),
                mode: if cfg!(target_os = "ios") {
                    bevy::window::WindowMode::BorderlessFullscreen(bevy::window::MonitorSelection::Primary)
                } else {
                    args.window.mode()
                },
                resolution: if cfg!(any(target_os = "android", target_os = "ios")) {
                    bevy::window::WindowResolution::new(w, h)
                } else {
                    bevy::window::WindowResolution::new(w, h).with_scale_factor_override(1.0)
                },
                position: args.window_at.map_or(WindowPosition::Automatic, WindowPosition::At),
                // Player 2's window in split screen never takes the focus (split.rs) ...
                focused: args.split_p2.is_none(),
                // ... and is borderless from the start: a frame taken off later shows the
                // window again, which on Windows activates it [documented: winit 0.30
                // `WindowFlags::apply_diff`, `SW_SHOW` after the first `SW_SHOWNOACTIVATE`].
                decorations: args.split_p2.is_none(),
                // ... and has no taskbar button of its own: the two halves are one game on
                // the taskbar, player 1's [design].
                skip_taskbar: args.split_p2.is_some(),
                // Taking over a load: shown once its loading screen is up (handoff.rs).
                visible: args.handoff.is_none(),
                resizable: !benchmarking,
                // Measuring frame times: not held to the display's refresh.
                present_mode: if args.log_frame_times.is_some() || benchmarking { bevy::window::PresentMode::AutoNoVsync } else { default() },
                // `NVF_SWAPCHAIN_LATENCY=<n>`: frames the swapchain may queue (images: n + 1;
                // Bevy's 2 otherwise), for measuring frame generation's pacing.
                desired_maximum_frame_latency: std::env::var("NVF_SWAPCHAIN_LATENCY").ok().and_then(|v| v.trim().parse::<u32>().ok()).and_then(std::num::NonZeroU32::new),
                ..default()
            }),
            ..default()
        });
    // Android handles controllers natively via ControllerDevices.java; gilrs does not support Android.
    #[cfg(target_os = "android")]
    let default_plugins = default_plugins.disable::<bevy::gilrs::GilrsPlugin>();
    pre_window.total = pre_window_start.elapsed().as_secs_f64();
    eprintln!("{}", pre_window.line());
    app.add_plugins(default_plugins)
    .insert_resource(pre_window)
    .add_plugins((window_icon::WindowIconPlugin, window_mode::WindowModePlugin, keep_awake::KeepAwakePlugin, hdr::HdrPlugin, photo_lights::PhotoLightsPlugin))
    .add_plugins(nvf_play::audio_out::AudioOutPlugin)
    .add_plugins((ArchivePlugin(game), lights::LightsPlugin, fog::FogPlugin, haze::HazePlugin, aerial::AerialPlugin, eye_adapt::EyeAdaptPlugin, emittance::EmittancePlugin, water::WaterPlugin, underwater_caustics::UnderwaterCausticsPlugin, tree::TreePlugin, terrain::TerrainPlugin, reflection::ReflectionPlugin, ripples::RipplesPlugin))
    .add_plugins(night_sky::NightSkyPlugin)
    .add_plugins((imagespace::ImageSpacePlugin, sky::SkyPlugin, atmo_luts::AtmoLutsPlugin, cloud_archetypes::CloudArchetypesPlugin, physical_aerial::PhysicalAerialPlugin, cloud_shadows::CloudShadowsPlugin, volumetric_clouds::VolumetricCloudsPlugin, graphics::GraphicsPlugin(graphics, msaa, frame_times), minimap_render::MinimapRenderPlugin))
    // The volumetric medium's light in the air (#3032 stage 3; off unless its row or its debug aid asks).
    .add_plugins((medium_air_grid::MediumAirPlugin, medium_air_light::AirLightPlugin))
    // Its solid cores of blended shapes (most only while the light is drawn).
    .add_plugins(solid_cores::SolidCoresPlugin)
    // The sun visibility factor: cloud and terrain shadows on the sun (off until a producer sets it).
    // Physical lighting's image-based light from the sky (graphics-enhanced.md §3.25); idle
    // without the row.
    .add_plugins(physical_ibl::PhysicalIblPlugin)
    .add_plugins((tone_presets::TonePresetsPlugin, lut::PresetLutPlugin))
    .add_plugins(sun_visibility::SunVisibilityPlugin)
    // The ambient occlusion's shader for the lighting (imported only under its def).
    .add_plugins(ssao_lighting::SsaoLightingPlugin)
    // Subsurface scattering (the row, part 6 of #3828's split): skin, eyes, hair, outfits.
    .add_plugins(sss::SssPlugin)
    // The thin surface buffer (#6151): one start line unless its developer aid asks for it.
    .add_plugins(surface_buffer::SurfaceBufferPlugin)
    // The bounce light volume: its shader for the lighting (imported only under its def), its bindings (only on request).
    .add_plugins(rtgi_volume::RtgiVolumePlugin)
    // Shadows of placed lights, the ALC shadows row (off by default).
    .add_plugins(light_shadows::LightShadowsPlugin(args.light_shadows.unwrap_or(light_shadows::LightShadowMode::Off)))
    .add_plugins(light_shadow_detail::LightShadowDetailPlugin)
    .add_plugins(mesh_terrain_blend::MeshTerrainBlendPlugin)
    // Glows of placed lights beyond the loaded cells at night (the Distant lights switch).
    .add_plugins(distant_lights::DistantLightsPlugin)
    // The switches the settings page weighs against the INI (`--play` only), for the
    // frame split's start-time decision (perf_overlay/split.rs).
    .add_plugins(perf_overlay::PerfOverlayPlugin(args.fps, play_settings.then(|| settings::given_switches(&args, &command_line()))))
    // Vsync as Bevy's default, off while frame times are measured; no frame-rate cap unless
    // --frame-cap asks for one (a measuring run only: the page's row decides otherwise).
    .add_plugins(frame_pace::FramePacePlugin(frame_pace))
    .add_plugins(anti_lag::AntiLagPlugin(args.latency_reduction))
    // Defaults snapshots this command-line/default choice before apply_stored reads the INI.
    .add_plugins(frame_gen::FrameGenPlugin(args.frame_generation.unwrap_or_default()))
    .add_plugins(frame_warp::FrameWarpPlugin)
    .add_plugins(blit_warm::BlitWarmPlugin)
    // Bevy's GPU occlusion culling: the Graphics row Occlusion culling, read at the start
    // (the test aid NVF_OCCLUSION_CULLING overrides it).
    .add_plugins(gpu_occlusion::GpuOcclusionPlugin { read_ini: play_settings || benchmark_reads_ini })
    // The driver's pipeline cache kept on disk (pipeline_disk_cache.rs).
    .add_plugins(pipeline_disk_cache::PipelineDiskCachePlugin)
    // Lights clustered on the CPU, Bevy's own fallback: its GPU clustering made about six
    // new GPU buffers a frame (10,235 in 30 s at night against 4,060 on the CPU), GPU
    // memory made and freed every frame behind the night stalls (#897; wgpu trace,
    // 2026-10-29).
    // NVF_GPU_CLUSTERING=1: Bevy's GPU clustering, with its per-view buffers kept from frame
    // to frame (bevy#25869 and bevy#26588 backported, engine/vendor/README.md).
    .add_systems(Startup, |mut clusters: ResMut<bevy::light::cluster::GlobalClusterSettings>| {
        if std::env::var("NVF_GPU_CLUSTERING").is_ok_and(|v| v == "1") && clusters.gpu_clustering.is_some() {
            info!("lights: clustered on the GPU (NVF_GPU_CLUSTERING=1)");
            return;
        }
        clusters.gpu_clustering = None;
        info!("lights: clustered on the CPU (GPU clustering made new buffers every frame)");
    })
    .add_plugins(grass::GrassPlugin(grass::GrassConfig {
        enabled: !args.no_grass,
        fade_start: args.grass_distance.max(0.0),
        fade_range: args.grass_fade_range.max(0.0),
        light: (grass_light[0].max(0.0), grass_light[1].max(0.0)),
        generate: fnv_world::grass::GrassSettings { min_size: args.grass_min_size, density_scale: args.grass_density.max(0.0), ..Default::default() },
    }))
    .add_plugins(draw_distance::DrawDistancePlugin(draw_distance::DrawDistances::new(&args)))
    // Small objects far away cast no sun shadows (shadow_thin.rs).
    .add_plugins(shadow_thin::ShadowThinPlugin(args.shadow_thin))
    .add_plugins(shadow_rate::ShadowRatePlugin { performance: performance_shadows })
    // The sun's cascades snapped to a grid anchored near the camera, then reached toward the sun
    // behind the player's body (sky::SUN_REACH_BACK) and held, in that order (shadow_anchor.rs).
    .add_plugins(shadow_anchor::ShadowAnchorPlugin)
    // Interiors draw the rooms seen through portals only (rooms.rs).
    .add_plugins(rooms::RoomsPlugin { off: args.no_room_culling, planes_off: args.no_occlusion_planes, planes_outdoors: args.occlusion_planes_outdoors })
    // Seamless doors' places on their layer slots, and the cameras and lights that go with the
    // player on the current one's (place_layers.rs; nothing to do with the row off).
    .add_plugins(place_layers::PlaceLayersPlugin)
    .insert_resource(ClearColor(Color::srgb(0.62, 0.72, 0.85)))
    .insert_resource(GlobalAmbientLight { brightness: 600.0, ..default() })
    .insert_resource(sky_state)
    .insert_resource(screen_modifiers)
    .insert_resource(fly::AutoFly(args.auto_fly))
    .insert_resource(lod::LodState::new(&world, lod_settings(&args), !args.no_lod && interior.is_none(), lodgen).with_origin(lod_origin))
    // What each object block holds by cell (#3014, the distant objects read it).
    .init_resource::<lod::BlockContents>()
    .insert_resource(TerrainSettings { tile: args.terrain_tile })
    // The terrain wireframe (#2149), off unless asked for: it builds nothing while off.
    .add_plugins(terrain_wireframe::TerrainWireframePlugin { on: args.terrain_wireframe })
    .insert_resource(terrain_wireframe::WireSource::of_records(world.lo, world.schema, world.index))
    .init_resource::<TerrainCache>()
    .init_resource::<imposters::Imposters>()
    .insert_resource(Streamer {
        radius: args.radius,
        loaded: Default::default(),
        fades: Default::default(),
        fade_secs: args.cell_fade.max(0.0),
        settled: false,
        arrival: None,
        per_frame: 1,
        spawning: Default::default(),
        dying: Default::default(),
        ahead: Default::default(),
        hide: args.hide.iter().map(|h| h.to_ascii_lowercase()).collect(),
        interior,
        light_scale: args.light_scale,
        managed: nav_state
            .iter()
            .flat_map(|n| n.travellers.iter().map(|t| t.reference))
            .chain(residents.iter().flat_map(|r| r.references()))
            .collect(),
        manage_actors: residents.as_ref().is_some_and(|r| r.all),
        stats: Default::default(),
        buffer: Default::default(),
        centre: None,
        waiting: Vec::new(),
        model_overrides: Default::default(),
        coop_areas: Vec::new(),
        travels: 0,
    })
    .insert_resource(world)
    .init_resource::<nvf_assets::actor::ActorParts>()
    // Cached models, actor parts and textures no live entity uses go after a grace time
    // (nvf_assets::release): otherwise every visited cell's GPU assets stay.
    .add_plugins(nvf_assets::AssetReleasePlugin)
    // Their keep limits follow the machine's RAM and GPU memory budget (memory_budget.rs).
    .add_plugins(memory_budget::MemoryBudgetPlugin)
    // wgpu's clean-up of finished GPU work on a thread of its own, not the render thread's
    // queue submit (gpu_poll.rs, #1427).
    .add_plugins(gpu_poll::GpuPollPlugin)
    .insert_resource(StartPose {
        position: start,
        heading: args.heading,
        pitch: args.pitch,
        fov: args.fov,
        overlay: !args.no_overlay,
        play: play.is_some(),
        msaa,
    })
    .insert_resource(args.clone())
    .init_resource::<codemod_weather::CodemodWeather>()
    .init_resource::<codemod_vfx::CodemodVfxState>()
    .init_resource::<codemod_vehicles::CodemodVehiclesRenderState>()
    .init_resource::<codemod_hud::CodemodHudState>()
    .init_resource::<codemod_projectiles::CodemodProjectileState>()
    .init_resource::<codemod_content::CodemodContentState>()
    .add_systems(Startup, (world::setup_root, setup, sky::setup_sky))
    .add_systems(Update, sky::tell_sky_colors.after(sky::update_sky))
    .add_systems(
        Update,
        codemod_weather::sync_and_fold
            .after(sky::weather_region)
            .before(sky::update_sky)
            .run_if(nvf_play::codemods::host_active),
    )
    .add_systems(
        Update,
        codemod_vfx::drive_vfx
            .after(nvf_play::PlaySet::Scripts)
            .before(imagespace::update_grade)
            .run_if(nvf_play::codemods::host_active),
    )
    .add_systems(
        Update,
        (
            codemod_hud::drive_codemod_hud,
            (codemod_projectiles::drive_codemod_projectiles, codemod_projectiles::attach_form_models.run_if(resource_exists::<GameData>)).chain(),
            codemod_content::drive_codemod_content,
            codemod_vehicles::drive_vehicles,
        )
            .after(nvf_play::PlaySet::Scripts)
            .run_if(nvf_play::codemods::host_active),
    )
    .add_systems(
        PostUpdate,
        (
            codemod_vfx::update_ropes_post_propagate,
            codemod_hud::publish_camera_projection,
        )
            .after(bevy::transform::TransformSystems::Propagate)
            .run_if(nvf_play::codemods::host_active),
    )
    .add_systems(Update, sky::tell_grade_sources.after(sky::update_sky))
    .add_systems(Update, (fly::fly.run_if(move || play.is_none() && !benchmarking), sky::sky_keys.run_if(move || play.is_none() && !benchmarking), sky::weather_region.after(nvf_play::PlaySet::Physics), sky::update_sky, sky::interior_clip, sky::update_clouds, sky::update_night_sky, world::stream.run_if(world::world_not_held).run_if(move || !synthetic_benchmark), imposters::update, fade::fade_cells, world::face_billboards, lod::update_lod, treelod::update_distant_trees, overlay, keys.run_if(move || !benchmarking)).chain())
    .add_systems(Update, world::note_other_cameras.after(world::stream))
    // 4 x 4 near's redraws by distance (#2676): after streaming spawned this frame's cells.
    .add_plugins(terrain_lod::TerrainLodPlugin)
    // The landscape's height map around the camera for terrain shadows (#2671); built only
    // while the Terrain shadows row (or NVF_PLAY_DEBUG_SUN_HEIGHTFIELD) wants it (sun_heightfield.rs).
    .add_plugins(sun_heightfield::SunHeightfieldPlugin)
    // Terrain shadow heights from that map, on the GPU (#2671); the Terrain shadows row
    // (terrain_shadows::follow_graphics) or NVF_PLAY_DEBUG_TERRAIN_SHADOWS turns them on,
    // nothing allocated or dispatched while off (terrain_shadows.rs).
    .add_plugins(terrain_shadows::TerrainShadowsPlugin)
    .add_systems(Update, (cell_buffer::remember, cell_buffer::tell_game).chain().after(world::stream))
    .add_systems(Update, world::script_markers.before(world::stream))
    // The start's cells read ahead under its picture hold, before `stream` may run.
    .add_systems(Update, world::read_ahead_under_hold.before(world::stream))
    .add_systems(Update, world::draw_waiting_actors.after(world::stream))
    // Actors of the next ring of cells read and prepared before they come into range.
    .insert_resource(readahead::ReadAhead::from_env())
    .add_systems(Update, readahead::read_ahead.run_if(world::world_not_held).after(world::stream).after(world::draw_waiting_actors))
    .add_systems(Last, readahead::report)
    .init_resource::<stream_pace::StreamPace>()
    .add_systems(First, stream_pace::follow)
    .add_systems(Last, stream_pace::report)
    .init_resource::<AnimCost>()
    .add_systems(Update, advance_animations)
    .add_systems(Update, particles::sync_idle_materials.after(anim_objects::hold).before(nvf_assets::material_anim::bind_rig_materials))
    // Vertex morphs (waving flags, sagging wires): docs/spec-notes/vertex-morphs.md.
    // [design, #5231] Written only while a visible entity draws the mesh: after this
    // frame's visibility propagation, before the asset events that carry it to the GPU.
    .add_observer(nvf_assets::morph::mark_morph_user)
    .add_systems(
        PostUpdate,
        nvf_assets::morph::play_vertex_morphs
            .after(bevy::camera::visibility::VisibilitySystems::VisibilityPropagate)
            .before(bevy::asset::AssetEventSystems)
            .run_if(nvf_play::photo_mode::view_live),
    )
    // [design, #2685] Manager morphs follow the active rig, including restored groups.
    .add_systems(Update, nvf_assets::morph::play_sequence_morphs.after(advance_animations))
    .init_resource::<activators::ActivatorStats>()
    .add_systems(
        Update,
        (nvf_assets::material_anim::bind_rig_materials, activators::drive, nvf_assets::material_anim::animate_rig_materials.run_if(nvf_play::photo_mode::view_live))
            .chain()
            .after(advance_animations)
            .after(nvf_play::PlaySet::Scripts),
    )
    .add_systems(Last, activators::report)
    .add_plugins(nvf_play::doors::DoorsPlugin)
    .add_plugins(destroyed::DestroyedPlugin)
    .add_plugins(view_hold::ViewHoldPlugin)
    // The full-detail scenery ring (#2701), off unless the settings or --graphics-only turn
    // it on: draw-only cells beyond the loaded ones (full_detail.rs).
    .add_plugins(full_detail::FullDetailPlugin)
    // Distant objects (#3014), off unless the settings or --graphics-only turn it on:
    // draw-only scenery beyond the ring the LOD blocks do not hold (distant_objects.rs).
    .add_plugins(distant_objects::DistantObjectsPlugin)
    // Test aid NVF_PLAY_TEST_GAME_DIGEST: the game's state at given times (game_digest.rs).
    .add_plugins(game_digest::GameDigestPlugin)
    .add_systems(Update, (doors::script_drawn, doors::register, doors::open_all.run_if(move || open_doors), doors::pose).chain().after(nvf_play::doors::DoorSystems).after(advance_animations))
    .init_resource::<locomotion::ActorAnimCost>()
    .add_systems(PreUpdate, actors::take_background_work)
    .init_resource::<world::LateMeshes>()
    .add_systems(PreUpdate, (world::take_cell_work, world::respecialize_late_meshes).chain())
    .add_systems(Last, world::report)
    .add_systems(Update, (locomotion::walk_test, locomotion::script_turns, locomotion::turn_to, locomotion::drive, weapons::reparent).chain())
    // Clips that drive actors' part materials (the Securitron screens), once posed.
    .add_systems(Update, actor_materials::pose.after(locomotion::drive).run_if(nvf_play::photo_mode::view_live))
    .add_systems(Update, actor_materials::pose_own.run_if(nvf_play::photo_mode::view_live))
    .init_resource::<actor_materials::PlayerRigMaterials>()
    .add_systems(Update, actor_materials::pose_player.after(nvf_play::player::BodySet))
    .add_systems(Update, timelapse.after(sky::update_sky))
    // Only the sun's casters that can shade the view's slice of each cascade (#1378).
    // Placed models' and effect models' billboard nodes face the camera (#2549).
    .add_systems(PostUpdate, world::face_camera.before(bevy::transform::TransformSystems::Propagate))
    .add_systems(PostUpdate, sky::sun_casters_over_slice.after(bevy::light::SimulationLightSystems::CheckLightVisibility))
    .add_systems(PostUpdate, shadow_rate::share_mirror_casters.after(sky::sun_casters_over_slice).after(player_body::near_shade_casters))
    // The sun's cascades' far bounds and texel sizes, logged when they change.
    .add_systems(PostUpdate, sky::log_sun_cascades.after(bevy::light::SimulationLightSystems::UpdateDirectionalLightCascades).before(shadow_anchor::anchor_cascades))
    .add_systems(Startup, (crash::report_start, report_archives, forget_missing_mod_models))
    .add_systems(Startup, move || cpu_placed.report())
    .add_plugins(start_times::StartTimesPlugin);
    // Android keeps local crash logs but exposes neither player-report collection nor its form.
    if !cfg!(target_os = "android") {
        app.add_plugins(reports::ReportsPlugin { plugins: args.plugins.clone(), data: args.data().to_path_buf(), mo2: fnv_install::mo2::usvfs_loaded(), mo2_folders: report_mo2_folders(&args), handoff: args.handoff.is_some(), start_kind: if args.load.is_some() { "save_load" } else { "new_game" } });
    }
    app.add_systems(Last, (crash::note_place, crash::test_device_lost, events_log::note_context, stray_commands::report, stall_watch::frame))
    // After Bevy's window-closed exit, which writes AppExit in Last too: before it, closing
    // the window left no clean-exit line and the run was reported as a native crash (#2203).
    .add_systems(Last, crash::report_exit.after(bevy::window::ExitSystems));
    if let Some(probe) = actor_feet::from_env() {
        app.insert_resource(probe).add_systems(Last, actor_feet::probe);
    }
    if let Some(radius) = args.actor_turn_test {
        app.insert_resource(locomotion::TurnTest { radius, started: 0, finished: 0, degrees: 0.0 })
            .add_systems(Update, locomotion::turn_test.before(locomotion::turn_to))
            .add_systems(Last, locomotion::turn_test_report);
    }
    if args.new_game {
        app.insert_resource(nvf_play::script::NewGame);
        if let Some(clock) = args.opening_clock(start_day) {
            app.insert_resource(clock);
        }
    }
    if args.no_messages {
        app.insert_resource(nvf_play::script::NoMessages);
    }
    nvf_play::voice::set_dialogue_subtitles(!args.no_dialogue_subtitles);
    nvf_play::voice::set_general_subtitles(!args.no_general_subtitles);
    app.insert_resource(nvf_play::voice::VoiceSettings { play: !args.no_voice, volume: args.voice_volume, fast_silent: args.pilot_fast_voice, ..Default::default() });
    app.insert_resource(nvf_play::sfx::SfxSettings { play: !args.no_sound, reverb: !args.no_reverb, occlusion: args.sound_occlusion, ..Default::default() });
    app.insert_resource(nvf_play::combat::HitMarks { show: args.hit_markers });
    if args.god {
        nvf_play::combat::set_god_mode(true);
    }
    app.insert_resource(nvf_play::music::MusicSettings { play: !args.no_music, volume: args.music_volume });
    app.insert_resource(if args.menu_pause == "original" { nvf_play::pause::MenuPause::Original } else { nvf_play::pause::MenuPause::Living });
    app.insert_resource(args.dialogue_look_settings());
    app.insert_resource(nvf_play::dialogue_zoom::ZoomSettings { enabled: !args.no_dialogue_zoom });
    app.insert_resource(nvf_play::dialogue_orbit::OrbitSettings { enabled: args.dialogue_free_camera });
    if let Some(hz) = args.physics_hz {
        app.insert_resource(nvf_play::phys_rate::ForcedRate(hz));
    }
    if let Some(manifest) = pilot_batch {
        let Some(save) = pending.as_ref() else { return AppExit::error() };
        let Some(start) = play else { return AppExit::error() };
        if let Err(why) = pilot::batch::install(&mut app, manifest, save.clone(), start, &args, npc_packages, resident_clock) {
            eprintln!("pilot batch: {why}");
            return AppExit::error();
        }
    }
    if let Some(p) = pending {
        app.insert_resource(p);
    }
    if args.menu {
        app.insert_resource(nvf_play::main_menu::MainMenuStart);
    } else if args.play {
        // A run that starts in the world: held behind a loading screen until its cells,
        // actors and scripts are ready (nvf_play::loading::StartCover).
        app.insert_resource(nvf_play::loading::StartCover);
    }
    if let Some(data) = play {
        // Travel reloads cells before streaming runs again; the play systems run in
        // nvf-play's own sets.
        // Streaming follows the camera, which the player systems move: stream after them.
        // The loading screen sends the travel in the Input set and reads in `Last` whether
        // the renderer is done: both this frame.
        // `--mo2` does not replace `SaveConfig`: the profile's `saves` folder is read for
        // `--load` only (`start_from_save`), and every save NVForever makes goes to its own
        // home folder, never into MO2's (maintainer decision 2026-11-18; #1526 phase 2b).
        // A benchmark's play mode (battle scenes, #5421) reads and writes nothing of the
        // player's: no INI, no key bindings, no launcher page, no saves (`BenchmarkRun`).
        if benchmarking {
            app.insert_resource(nvf_play::BenchmarkRun);
        } else {
            install_code_mods(&mut app, &args, fnv_install::EngineHome::user);
        }
        app.add_plugins(nvf_play::PlayPlugin(data))
            .add_systems(Update, (worldspace::switch, world::travel, world::cell_image_space, world::cell_lighting).chain().after(nvf_play::PlaySet::Input).before(world::stream).before(sky::weather_region))
            // Seamless doors' render side: the staged place, its swap (#5771).
            .add_plugins(world::SeamlessWorldPlugin)
            .add_plugins(pipeline_gate::PipelineGatePlugin)
            .add_plugins(backend_note::BackendNotePlugin)
            // Meshes drawn unculled under the loading screen (pipeline_prewarm.rs).
            .add_plugins(pipeline_prewarm::PipelinePrewarmPlugin)
            .add_systems(Update, world::loading_gate.after(world::draw_waiting_actors))
            .configure_sets(Update, nvf_play::PlaySet::Physics.before(world::stream));
        // Animation groups scripts play on objects (object_anims.rs).
        app.add_plugins(object_anims::ObjectAnimsPlugin);
        // Owned Code Mods 0.2 Phase 2B animation clip layers, bone-attached props, and weather-tick observer.
        app.add_plugins(codemod_anim::CodemodAnimPlugin);
        // The flashlight's light on the front of the player's body (flashlight.rs).
        app.add_plugins(flashlight::FlashlightPlugin);
        // A room as the bounce light's solver takes it: only with its developer aid (rtgi_collect.rs).
        rtgi_collect::add(&mut app, rtgi_collect::wanted());
        // The bounce light solved on the GPU under the loading screen: only with its row or developer aid (rtgi_volume/entry.rs).
        rtgi_volume::entry::add(&mut app);
        // The exterior bounce light's window, solved a frame at a time: only with its row or developer aid (rtgi_window.rs).
        rtgi_window::add(&mut app);
        // The bounce light's budget: the driver's structure sizes and the ceiling's aid (rtgi_volume/budget.rs).
        rtgi_volume::budget::configure();
        // Ray-traced lamp shadows, slice S1a's plumbing: only with its developer aid (rt_shadows.rs).
        rt_shadows::add(&mut app);
        // Textures scripts swap on references' shapes (texture_swap.rs).
        app.add_plugins(texture_swap::TextureSwapPlugin);
        // Effect shaders and actor alpha scripts and magic effects ask for (effect_shaders.rs).
        app.add_plugins(effect_shaders::EffectShadersPlugin);
        app.add_plugins(vats_highlight::VatsHighlightPlugin);
        // How many refracting meshes are in view, for the log (refraction.rs).
        app.add_plugins(refraction::RefractionPlugin);
        // The lock and the bobby pin of the lockpicking menu (lockpick_view.rs).
        app.add_plugins(lockpick_view::LockpickViewPlugin);
        // The table, wheel and chips of the roulette menu (roulette_view.rs).
        app.add_plugins(roulette_view::RouletteViewPlugin);
        // The blackjack table (blackjack_view.rs).
        app.add_plugins(blackjack_view::BlackjackViewPlugin);
        // The reels turning on the placed slot machine, its arm and spin camera (slots_view.rs).
        app.add_plugins(slots_view::SlotsViewPlugin);
        // Test aid NVF_PLAY_TEST_TERRAIN_PARALLAX_AB: the terrain parallax's readback (#3322).
        terrain_parallax_ab::install(&mut app);
        // The terminal's monitor (terminal_view.rs).
        app.add_plugins((terminal_view::TerminalViewPlugin, terminal_view::DialogueTerminalPlugin));
        dialogue_pipboy::install(&mut app);
        // A weapon's scope: its picture, night vision and sway (scope_view.rs).
        app.add_plugins(scope_view::ScopeViewPlugin);
        // The poker table (poker_view.rs).
        app.add_plugins(poker_view::PokerViewPlugin);
        // The Caravan table in 3D (caravan_view.rs).
        app.add_plugins(caravan_view::CaravanViewPlugin);
    }
    if let Some(a) = actor_world {
        if let Some(c) = creator_data.take() {
            app.insert_resource(c);
        }
        app.insert_resource(a);
        let force_point = match args.head_track_point.as_deref().map(|p| parse_vec::<3>(p).ok_or(p)) {
            Some(Err(p)) => return fail(format!("--head-track-point {p}: expected x,y,z")),
            Some(Ok(p)) => Some(p),
            None => None,
        };
        // Also with --no-head-tracking: the settings page can switch it on.
        app.add_plugins(head_look::HeadLookPlugin { enabled: !args.no_head_tracking, camera_is_player: args.head_track_camera, force_point });
        rigid_head_probe::install(&mut app);
        app.add_plugins(turret_aim::TurretAimPlugin);
        // Also with --no-foot-ik: the settings page can switch it on.
        app.add_plugins(foot_ik::FootIkPlugin { enabled: !args.no_foot_ik });
        // Off unless --npc-diagonal-movement: the settings page can switch it on.
        app.add_plugins(npc_diagonal::NpcDiagonalPlugin { on: args.npc_diagonal_movement });
        app.add_plugins(upright::UprightPlugin);
        // DLLs other programs put into the game from its folder, named in the log (#6058).
        app.add_plugins(foreign_modules::ForeignModulesPlugin);
        // Actors jumping and falling: their jump and landing clips (actor_jumps.rs); the
        // --npc-travel walkers' too, without --play.
        app.add_plugins(actor_jumps::ActorJumpsPlugin { physics: play.is_some() });
        if play.is_some() {
            // The player's own body (player_body.rs): needs the actor records.
            app.add_plugins(creator_view::CreatorViewPlugin { light_scale: args.light_scale });
            // The Vigor Tester's machine: its camera and lights, the room behind it.
            app.add_plugins(vigor_view::VigorViewPlugin);
            app.add_plugins((player_body::PlayerBodyPlugin { first_person_body: args.first_person_body, weapon_sway: !args.no_weapon_sway, head_bob: args.head_bob, weapon_lower: !args.no_weapon_lower, true_iron_sights: !args.no_true_iron_sights, third_motion: args.third_person_motion }, stealth_field::StealthFieldPlugin, pipboy_arm::PipBoyArmPlugin, deaths::DeathsPlugin, limbs::LimbsPlugin, ragdoll::RagdollPlugin, swing_traps::SwingTrapsPlugin, wrecks::WrecksPlugin, shot_fx::ShotFxPlugin, particles::ParticlesPlugin, dismember::DismemberPlugin, grass_fire_fx::GrassFireFxPlugin, pipboy_check::PipBoyCheckPlugin));
            app.insert_resource(nvf_play::aim_zoom::Scope3d { on: args.scope_3d, lens: false });
            // Advanced Movement's parts are off unless switched on, Advanced Recoil on under
            // the Global Toggle [design: the owner, 2026-11-16, "make sure all advanced
            // movement features are off by default except the improved/advanced recoil"];
            // Weapon Inertia (`PlayerBody`, above) is on too since the owner's decision of
            // 2026-11-30 (#4682, #4940).
            let mut inertia = nvf_play::inertia::MovementInertia::switched(args.movement_inertia);
            inertia.weapon_handling = args.weapon_handling;
            inertia.smooth = args.animation_smoothing;
            inertia.recoil = !args.no_advanced_recoil;
            inertia.sprint = args.sprint;
            inertia.advanced = !args.no_advanced_movement;
            app.insert_resource(inertia);
            app.add_plugins(decals::DecalsPlugin);
            app.add_plugins(knockouts::KnockoutsPlugin);
            // Co-op: idle until a lobby is opened or joined.
            // Split screen's player 2 joins the lobby player 1's game opened for this PC.
            let p2_join = args.split_p2.as_deref().and_then(split::p2_join).map(|(at, secret)| split::join_text(at.port(), secret));
            let coop_name = if args.split_p2.is_some() { split::P2_NAME.to_string() } else { "Courier".to_string() };
            app.add_plugins(coop::CoopPlugin(coop::Config { host: args.host, join: p2_join.or_else(|| args.join.clone()), name: coop_name }));
            // Emotes on the player's body and the other players' puppets (emote_play.rs).
            app.add_plugins(emote_play::EmotePlayPlugin);
            // The other players' raised Pip-Boy arm on their puppets (puppet_pipboy.rs).
            app.add_plugins(puppet_pipboy::PuppetPipboyPlugin);
            // The other players' eating, drinking and injecting on their puppets (puppet_use.rs).
            app.add_plugins(puppet_use::PuppetUsePlugin);
            // The other players' name tags over their drawn heads, seated or not (mate_heads.rs).
            app.add_plugins(mate_heads::MateHeadsPlugin);
            app.add_plugins(split::SplitPlugin(split::SplitArgs { start: args.split, p2: args.split_p2.clone() }));
            // The stress tests' samples (NVF_PLAY_TEST_SAMPLE; nothing without it).
            app.add_plugins(stress_sample::StressSamplePlugin);
            // The span profile (NVF_PLAY_TEST_PROFILE; nothing without it; profile.rs).
            app.add_plugins(profile::ProfilePlugin);
            app.add_plugins(frame_telemetry::FrameTelemetryPlugin(args.data().to_path_buf()));
            app.insert_resource(death_cam::DeathCam::with_imod(death_imod)).add_plugins(death_cam::DeathCamPlugin);
            // The player knocked down (player_knockdown.rs).
            app.add_plugins(player_knockdown::PlayerKnockdownPlugin);
            app.add_plugins((cell_resets::CellResetsPlugin, resurrect::ResurrectPlugin, appearance::AppearancePlugin, zones::ZonesPlugin));
            // Weapon models scripts set, drawn (weapon_models.rs).
            app.add_plugins(weapon_models::WeaponModelsPlugin);
            // What drawn NPCs wear and hold follows their inventories (outfits.rs).
            app.add_plugins(outfits::OutfitsPlugin);
            if shadow_probe::enabled() {
                app.add_plugins(shadow_probe::ShadowProbePlugin);
            }
            app.add_plugins(lips::LipsPlugin { enabled: !args.no_lip, idle: !args.no_face_idle });
            // The sounds clips and doors name (anim_sounds.rs).
            app.add_plugins(anim_sounds::AnimSoundsPlugin);
            // Add-on nodes', projectiles' and actors' weapons' sounds (own_sounds.rs).
            app.add_plugins(own_sounds::OwnSoundsPlugin);
            // The conversation's actor turns to the player (dialogue_look.rs).
            app.add_plugins(dialogue_look::DialogueLookPlugin);
            // AttachUIComponent's rects over their model nodes (ui_attach.rs, #1835).
            app.add_plugins(ui_attach::UiAttachPlugin);
            // ProjectUITile's off-screen textures bound onto target model surfaces (ui_project.rs, #2418).
            app.add_plugins(ui_project::UiProjectPlugin);
            // Who says a line to someone turns to them (speech_look.rs).
            app.add_plugins(speech_look::SpeechLookPlugin);
            // Who perceives whom (detection.rs): the drawn actors and the player.
            app.add_plugins(detection::DetectionPlugin);
            // The weather's wind on the bodies that respond to it, the tumbleweeds (tumble.rs).
            app.add_plugins(tumble::TumblePlugin);
            // The main menu draws no 3D behind its slideshow (menu_view.rs, #4918).
            app.add_plugins(menu_view::MenuViewPlugin);
            // Alerted actors draw their weapons and look at what alerted them (alert.rs).
            app.add_plugins(alert::AlertPlugin);
            // Fighters look angry (combat_face.rs; lips.rs draws the face).
            app.add_plugins(combat_face::CombatFacePlugin);
            // Alerted creatures raise their claws and hands (creature_stance.rs).
            app.add_plugins(creature_stance::CreatureStancePlugin);
            // Robots and Mr. House light up as they talk (talk_clips.rs).
            app.add_plugins(talk_clips::TalkClipsPlugin);
            // Actors sneaking by script or package (sneaking.rs).
            app.add_plugins(sneaking::SneakingPlugin);
            // Actors swimming in water (swimming.rs).
            app.add_plugins(swimming::SwimmingPlugin);
            // Actors limping on a crippled leg (limping.rs).
            app.add_plugins(limping::LimpingPlugin);
            // Actors' sizes and slope limits for their paths (nav_bodies.rs, #5547).
            app.add_plugins(nav_bodies::NavBodiesPlugin);
            // Actors drawn at a script's scale (actor_scale.rs).
            app.add_plugins(actor_scale::ActorScalePlugin);
            // Creatures' own speeds and alert stance (creature_pace.rs).
            app.add_plugins(creature_pace::CreaturePacePlugin);
            // How fast chosen actors walk (NVF_PLAY_TEST_WALK_PROBE; nothing without it).
            app.add_plugins(walk_probe::WalkProbePlugin);
            // Where chosen actors' bodies hang, this place or the staged one
            // (NVF_PLAY_TEST_BODY_WATCH; nothing without it).
            app.add_plugins(body_watch::BodyWatchPlugin);
            // Heads held by a script's Look (script_look.rs).
            app.add_plugins(script_look::ScriptLookPlugin);
            // Actors in Combat attack their target (npc_combat.rs).
            app.add_plugins(npc_combat::NpcCombatPlugin);
            // NPCs heal with the stimpaks they carry (npc_stimpaks.rs).
            app.add_plugins(npc_stimpaks::NpcStimpaksPlugin);
            // Co-op matches in the world: the Five Finger Fillet table, the darts' models and
            // arm, the pool balls and cue (idle outside a match).
            app.add_plugins((fillet_stage::FilletStagePlugin, darts_world::DartsWorldPlugin, pool_world::PoolWorldPlugin));
            // A slot machine played in the world: the body's idles and win celebration
            // (slots_seat.rs).
            app.add_plugins(slots_seat::SlotsSeatPlugin);
            // The drinking contest's win shot: the stage camera and its fill light (drink_stage.rs).
            app.add_plugins(drink_stage::DrinkStagePlugin);
            // Arm wrestling: the wrestlers' right arms posed from the bout (armwrestle_arm.rs).
            app.add_systems(PostUpdate, armwrestle_arm::arms.before(bevy::transform::TransformSystems::Propagate));
            // Seated at the arm-wrestling table: forearms rested on the top, under the match's
            // pose (armwrestle_free_arm.rs).
            app.add_systems(PostUpdate, armwrestle_free_arm::rest.before(armwrestle_arm::arms));
            // The match's camera, close over the shoulder onto the clasp (armwrestle_view.rs).
            app.add_systems(PostUpdate, armwrestle_view::camera.before(bevy::transform::TransformSystems::Propagate));
            // The end of a bout: the winner cheers, the loser looks beaten, the camera in front of the
            // pair, then a fade back (armwrestle_end.rs).
            app.add_plugins(armwrestle_end::ArmEndPlugin);
            // Creatures fight with their body weapons and switch between them (body_weapons.rs).
            app.add_plugins(body_weapons::BodyWeaponsPlugin);
            // Scripted weapon use: UseWeapon, Use Weapon packages (use_weapon.rs).
            app.add_plugins(use_weapon::UseWeaponPlugin);
            app.add_plugins(combat_tactics::CombatTacticsPlugin);
            // Fights started by hits; the player's yield (provoked.rs).
            app.add_plugins(provoked::ProvokedPlugin);
            // How fighters aim, shoot and bite (attack_anims.rs).
            app.add_plugins(attack_anims::AttackAnimsPlugin);
            // What the actors' bodies do, told to the rules (anim_state.rs).
            app.add_plugins(anim_state::AnimStatePlugin);
            // JIP's NIF block functions on the drawn nodes (nif_mirror.rs).
            app.add_plugins(nif_mirror::NifMirrorPlugin);
            // JIP's extra render-to-texture cameras (AttachExtraCamera / ProjectExtraCamera).
            app.add_plugins(extra_camera::ExtraCameraPlugin);
            // kNVSE's replacement animations on the drawn actors (anim_paths.rs).
            app.add_plugins(anim_paths::AnimPathsPlugin);
        }
    }
    #[cfg(any(test, debug_assertions, feature = "dev-aids"))]
    room_beam_census::install(&mut app);
    if play.is_some() {
        app.add_systems(Update, (script_weather, worldspace::script_sky, sky::fade_cadence, sky_follows_game, sky::sync_weather_fog, sky::sync_weather_visuals).chain().before(codemod_weather::sync_and_fold).before(sky::update_sky));
        #[cfg(any(test, debug_assertions, feature = "dev-aids"))]
        if let Some(target) = &args.preview_weather {
            weather_preview::install(&mut app, target);
        }
        app.add_systems(Update, settings::script_fov.before(nvf_play::PlaySet::Scripts));
        // The weather's sounds, precipitation and lightning (weather_fx.rs).
        app.add_plugins(weather_fx::WeatherFxPlugin);
    }
    if play.is_some() || residents.is_some() {
        // Idle animations (idles.rs): after the game asked for them (scripts, packages,
        // dialogue lines), before the actors are posed. The player's body, posed earlier
        // in the frame, takes them up in the next one.
        app.init_resource::<idles::Idles>()
            .init_resource::<idles::IdleHolds>()
            .add_systems(Update, idles::drive.after(nvf_play::PlaySet::Scripts).after(residents::drive).before(locomotion::walk_test))
            .add_systems(Last, idles::report);
        // The props idles hold (anim_objects.rs): after the idles started and ended.
        app.init_resource::<anim_objects::AnimObjects>()
            .add_systems(Startup, anim_objects::read)
            .add_systems(Update, anim_objects::hold.after(idles::drive).before(advance_animations))
            .add_systems(Update, idles::play_npc_sequences.after(idles::drive).before(locomotion::drive))
            .add_systems(Last, anim_objects::report);
    }
    app.init_resource::<idles::PlayerIdles>();
    if let Some(f) = furnishings {
        // After the travellers moved, before the actors are posed.
        app.insert_resource(f)
            .add_systems(Startup, furniture::log_startup)
            .add_systems(Update, (furniture::seat_orders, furniture::drive_actors).chain().after(nav::drive).before(locomotion::walk_test))
            .add_systems(Last, furniture::report);
    }
    if !args.pilot.is_empty() || args.pilot_follow {
        app.add_plugins(pilot::PilotPlugin { follow: args.pilot_follow, chains: args.pilot.clone(), expect: args.pilot_expect.clone(), out: args.pilot_out.clone(), campaign: args.pilot_campaign, set_given: args.pilot_given, god: !args.pilot_no_god, known: args.pilot_known.clone(), save_load: args.pilot_save_load, minutes: args.pilot_minutes, from: args.pilot_from });
    }
    if reuse_pilot || !args.pilot.is_empty() || args.pilot_follow {
        if args.pilot_low_render {
            pilot_frame::install_low_render(&mut app);
        }
        if let Some(speed) = pilot_speed {
            pilot_frame::install_speed(&mut app, speed);
        }
    }
    if let Some(n) = nav_state {
        let follow = n.follow;
        let has_residents = residents.is_some();
        app.insert_resource(n).add_systems(Startup, nav::log_startup).add_systems(
            Update,
            // After the read-ahead, which sets its loading-screen rule (`ReadAhead::unseen`) for this frame.
            (nav::drive.after(world::stream).after(readahead::read_ahead), nav::follow_camera.after(fly::fly).before(world::stream), nav::draw.after(nav::drive)),
        ).add_systems(
            Last,
            nav::report,
        );
        if play.is_some() {
            app.init_resource::<nav::Phase2bNavSlot>()
                .add_systems(Startup, nav::install_phase2b_nav_provider)
                .add_systems(
                    Update,
                    nav::publish_phase2b_nav_graph
                        .after(nvf_play::PlaySet::Activation)
                        .before(nvf_play::PlaySet::Scripts),
                );
            if has_residents {
                app.add_systems(
                    Update,
                    (
                        nav::clear_phase2b_nav_graph,
                        codemod_world_builder::sync_runtime_navmesh_regions,
                    )
                        .chain()
                        .after(nvf_play::PlaySet::Scripts)
                        .before(residents::drive),
                );
            } else {
                app.add_systems(
                    Update,
                    (
                        nav::clear_phase2b_nav_graph,
                        codemod_world_builder::sync_runtime_navmesh_regions,
                    )
                        .chain()
                        .after(nvf_play::PlaySet::Scripts),
                );
            }
        }
        if let Some(r) = residents {
            app.insert_resource(r)
                .add_systems(Startup, residents::log_startup)
                .add_systems(Update, residents::drive.after(cell_buffer::remember).after(readahead::read_ahead).after(nvf_play::PlaySet::Scripts).before(nav::drive))
                .add_systems(Update, residents::melee_knockback::arrange.after(residents::drive).run_if(resource_exists::<nvf_play::MeleeKnockbackAid>))
                .add_systems(Last, residents::report.after(bevy::window::ExitSystems));
            // Patrols and sandboxes go on after a load where the save had them.
            if play.is_some() {
                nvf_play::save::add_save_hook(&mut app, residents::SAVE_HOOK);
            }
            // Load doors: bodies fade out and in, the doors sound (door_fade.rs).
            app.init_resource::<door_fade::DoorFades>()
                .add_message::<nvf_play::world_sounds::DoorPassed>()
                .add_systems(Update, door_fade::fade.after(residents::drive).before(locomotion::walk_test))
                .add_systems(Last, door_fade::report);
        }
        if play.is_none() {
            // Travellers' door trips (and the camera following one) use the play mode's
            // travel message; without --play, the renderer applies it alone.
            app.add_message::<nvf_play::Travel>();
            if follow {
                app.add_systems(Update, (worldspace::switch, world::travel).chain().after(nav::drive));
            }
        }
    }
    if args.screenshot.is_some() {
        app.add_systems(Update, screenshot_and_exit);
    }
    if let Some(secs) = args.run_seconds {
        #[allow(clippy::too_many_arguments)]
        let summary = move |time: Res<Time>,
                            clocks: RunClocks,
                            streamer: Res<Streamer>,
                            lod: Res<lod::LodState>,
                            grass: Res<grass::GrassCache>,
                            actors: Option<Res<actors::ActorWorld>>,
                            anim: Res<AnimCost>,
                            actor_anim: Res<locomotion::ActorAnimCost>,
                            mut commands: Commands,
                            mut run_time: ResMut<handoff::RunTime>,
                            mut t: Local<(f32, u32)>| {
            // While a menu holds the picture (the virtual clock is paused: --menu-pause
            // original, the Esc pause menu) the limit counts real time, so a run always
            // ends.
            // The start's loading screen does not count: the run's seconds are counted
            // from when it comes down (nvf_play::loading::StartCover).
            if !clocks.3.as_deref().is_some_and(|l| l.starting()) {
                // (A clock running at no speed, the classic VATS style's full stop, counts
                // real time as well.)
                let still = clocks.0.is_paused() || nvf_play::pause::stands_still(false, clocks.0.relative_speed());
                t.0 += if still { clocks.1.delta_secs().min(0.25) } else { time.delta_secs() };
            }
            t.1 += 1;
            // A hand-over to a new run (handoff.rs) gives it the seconds that are left.
            run_time.0 = t.0;
            // The seconds a late start held the world test aids back (`--play` with
            // NVF_PLAY_AIDS_FROM_SCRIPTS, `nvf_play::pause::WorldAidClock`) are added, so
            // their last steps still run.
            let held = clocks.2.as_deref().map_or(0.0, |w| w.held_secs());
            if t.0 >= secs + held {
                if held > 0.0 {
                    info!("--run-seconds {secs}: run {held:.1} s longer, as long as the world test aids were held back");
                }
                let (baked, cached) = lod.gen.as_ref().map_or((0, 0), |g| (g.baked, g.cached));
                info!(
                    "run finished after {:.1}s: {} cells loaded in total, {} loaded now, {} frames ({:.1} per second), generated LOD chunks {} baked, {} from the cache, actors {:?}",
                    t.0, streamer.stats.cells_loaded, streamer.loaded.len(), t.1, t.1 as f32 / t.0, baked, cached, streamer.stats.actors
                );
                info!("distant LOD at the end: {}", lod.describe());
                info!("distant LOD blocks over the run: {}", lod.block_stats.describe());
                info!("distant LOD terrain surfaces: {}", lod.surfaces.describe());
                info!("grass at the end: {}, {} generated in total in {:.0} ms", grass.describe(), grass.plants_generated, grass.build_ms);
                info!(
                    "animation: up to {} clips playing at once, {:.3} ms per frame on average, {:.2} us per clip and frame, {} switches of nodes shown and hidden by visibility tracks",
                    anim.peak,
                    anim.total.as_secs_f64() * 1e3 / f64::from(anim.frames.max(1)),
                    anim.total.as_secs_f64() * 1e6 / anim.clip_frames.max(1) as f64,
                    anim.switched
                );
                let c = &*actor_anim;
                if c.actor_frames == 0 {
                    info!("actor animation: no actors posed");
                } else {
                    // The us per actor figure is approximate: `total` less `held_time` still holds
                    // the loop's cost on held actors, divided by sampled actor frames only, so
                    // many held corpses can raise it.
                    info!(
                    "actor animation: up to {} actors posed at once, {:.3} ms per frame on average, {:.2} us per actor and frame, {:.2} clips per actor and frame ({:.1}% of actor frames with more than one clip), {:.1} tracks per actor and frame",
                    c.peak,
                    c.total.as_secs_f64() * 1e3 / f64::from(c.frames.max(1)),
                    c.total.saturating_sub(c.held_time).as_secs_f64() * 1e6 / c.actor_frames.max(1) as f64,
                    c.layer_frames as f64 / c.actor_frames.max(1) as f64,
                    100.0 * c.blend_frames as f64 / c.actor_frames.max(1) as f64,
                    c.tracks as f64 / c.actor_frames as f64
                    );
                    info!("actor turns: {} actor frames playing a turn-on-the-spot clip", c.turn_frames);
                    info!("actor idle under movement: {} actor frames with the idle laid under another clip", c.under_frames);
                    info!("actor moves without a clip: {} actor frames moving with no movement clip showing; {} actor frames of a creature's blow on its head and neck over its run", c.clipless_frames, c.head_blow_frames);
                }
                if c.held_frames + c.dead_tracks > 0 {
                    info!(
                        "death poses: {} actor frames held without sampling ({} at the clip's end), {} more at the clip's end sampled ({:.2} finished poses per frame), {} tracks sampled on dead actors ({:.1} per frame), {:.2} us per held pose (in the actor animation line's ms, not its per actor figures)",
                        c.held_frames,
                        c.finished_held_frames,
                        c.finished_sampled_frames,
                        (c.finished_held_frames + c.finished_sampled_frames) as f64 / f64::from(c.frames.max(1)),
                        c.dead_tracks,
                        c.dead_tracks as f64 / f64::from(c.frames.max(1)),
                        c.held_time.as_secs_f64() * 1e6 / c.held_frames.max(1) as f64
                    );
                }
                if let Some(a) = actors {
                    let fg = a.facegen.lock().expect("facegen cache");
                    info!(
                        "FaceGen: {} shapes morphed, {} faces textured, {} skins textured ({} offsets made ahead on a worker thread, {} of them drawn), {} shapes tinted in the shader ({:.1} ms making offsets, {:.1} ms reading .egt files), {} EGMs not matching their shape",
                        fg.morphed_shapes,
                        fg.faces_tinted,
                        fg.skins_tinted,
                        fg.offsets_ahead,
                        fg.offsets_ahead_used,
                        fg.shapes_tinted,
                        fg.offset_time.as_secs_f64() * 1e3,
                        fg.egt_time.as_secs_f64() * 1e3,
                        fg.mismatched
                    );
                }
                commands.write_message(AppExit::Success);
            }
        };
        app.init_resource::<handoff::RunTime>().add_systems(Update, summary);
    }
    // A stored or quality benchmark says it once its rows are set (`fix_smooth_terrain`).
    // A battle scene's play mode (#5421) does not fix it through the play mode's settings.
    if (play.is_none() || benchmarking) && !stored_benchmark && !quality_benchmark {
        app.add_systems(Startup, || info!("{}", nvf_play::smooth_terrain::describe()));
    }
    if stored_benchmark {
        settings::register_for_benchmark(&mut app, benchmark_reads_ini);
    }
    if quality_benchmark {
        settings::register_for_benchmark_quality(&mut app);
    }
    if play.is_some() {
        // The console's render toggles (`tll` and the like): the game's own state.
        console_toggles::register(&mut app);
    }
    if args.play {
        // Panels of live in-game tools (#5831); idle until a tool opens one.
        app.add_plugins(tool_panel::ToolPanelPlugin);
        // The visual preset editor (#5831) on that panel; closed until its binding.
        app.add_plugins(preset_editor::PresetEditorPlugin);
        let dev_cfg = codemod_devtools::CodemodDevToolsConfig::from_args_and_env(
            args.codemod_dev,
            args.codemod_dev_open,
        );
        register_codemod_devtools(&mut app, dev_cfg);
    }
    if play_settings {
        settings::register(&mut app);
        dlss_download::add(&mut app);
        quality_probe::register(&mut app);
        if !reuse_pilot {
            app.init_resource::<handoff::Handoff>().add_systems(Update, (handoff::leave, handoff::reveal.after(world::loading_gate), handoff::hold_restore.after(handoff::reveal)));
            handoff::add_end_now(&mut app);
            // A load's new run lowers the old window's cover (handoff/cover.rs).
            app.add_systems(Last, handoff::lower_cover);
        }
        if let Some(why) = load_failed {
            app.insert_resource(handoff::LoadFailed(why)).add_systems(Update, handoff::tell_load_failed);
        }
        if let Some(file) = args.handoff.clone() {
            if let Some(old) = handoff::OldRun::open(&file) {
                app.insert_resource(old);
            }
            match &handoff_marked {
                Some(Err(e)) => warn!("handoff: started as the new run, but cannot tell the old run so ({}: {e}); it ends after {} s", handoff::started_marker(&file).display(), handoff::JOIN_WAIT_SECS),
                _ => info!("handoff: started as the new run (ready file {})", file.display()),
            }
            app.insert_resource(handoff::Hidden::new(file, args.window_maximized)).add_systems(First, handoff::watch_old_run);
            // The save waits from the first frame, not only once `hold_restore` has run:
            // the first frame's Update takes seconds (7.2 s observed), long enough for the
            // script data to come in during it, and `run_scripts` took it, putting the
            // save back before the old run had ended, when it ran before `hold_restore`
            // (#2210).
            if let Some(mut s) = app.world_mut().get_resource_mut::<nvf_play::script::ScriptState>() {
                s.held = true;
            }
        }
        nvf_play::save::add_save_hook(&mut app, sky::SAVE_HOOK);
    }
    if args.window_maximized && args.handoff.is_none() {
        app.add_systems(Startup, |mut w: Query<&mut Window, With<bevy::window::PrimaryWindow>>| {
            if let Ok(mut w) = w.single_mut() {
                w.set_maximized(true);
            }
        });
    }
    // Every schedule in the main app and the render sub-app runs on Bevy's single-threaded
    // executor (#2059, #5237). Most schedules hold chains of small systems or run per view
    // (`Core3d`), so `MultiThreadedExecutor` spends more time waking and parking
    // `ComputeTaskPool` workers than the systems gain from running side by side [hypothesis].
    // The frame times [observed 2026-12-01, Windows 11 virtual machine,
    // Ryzen 7 5700X / RTX 4080 SUPER, enhanced preset at 1080p, frames held by the CPU,
    // three alternated runs a mode, `update-only` -> `all`: Goodsprings 11.46 -> 9.16 ms,
    // the Strip at night 11.48 -> 9.29 ms, RocketLabMid 11.87 -> 9.24 ms, the Prospector
    // Saloon with ALC shadows on Quality 8.98 -> 6.52 ms, running east from Goodsprings
    // 12.00 -> 9.66 ms]. The `Startup` schedules take about half a second longer in a row;
    // the loading screen comes down about as soon or sooner.
    // Systems that parallelize internally over `ComputeTaskPool` (`propagate_parent_transforms`,
    // `check_visibility_cpu_culling`, `EarlyFinish`, `detection`) keep using the pool, whose
    // size this does not change.
    // Installed as a plugin so the switch happens in `finish()`: after every plugin's `build()`
    // and after the `finish()` of the plugins added before this one, and before
    // `PipelinedRenderingPlugin::cleanup()` takes `RenderApp` out of `App`. A schedule first
    // created later would keep Bevy's default: in the `finish()` of a plugin added after this
    // one (`benchmark::install` below may add some) or of a plugin registered on a sub-app
    // (`App::finish` runs those last). None of them creates one today.
    // On macOS and iOS the render sub-app's `Render` schedule keeps Bevy's default: see
    // `SingleThreadedSchedulesPlugin`.
    // Test aid `NVF_PLAY_TEST_UPDATE_EXECUTOR`: `multi` puts Bevy's default back everywhere;
    // `update-only` keeps only `Update` single-threaded (#2059 baseline) for A/B checks.
    // Measurements: docs/design/frame-rate-audit.md, section 9.
    app.add_plugins(SingleThreadedSchedulesPlugin(ScheduleExecutorMode::from_env()));
    if let Some(job) = benchmark {
        benchmark::install(&mut app, job, launched);
    }
    #[cfg(not(target_os = "android"))]
    deferred_present::install(&mut app);
    #[cfg(target_os = "ios")]
    app.add_plugins(ios_input::IosInputPlugin);
    let exit = app.run();
    // The device-polling thread ended and waited for before anything else (gpu_poll.rs, #1825):
    // on Linux a thread still polling while `main` returns faults inside the GPU driver's
    // destructors, and Streamline's shutdown below wants no Vulkan call in parallel.
    gpu_poll::stop();
    // The app and its renderer are gone; Streamline shut down before the device and instance it
    // used (dlss/, "Shutdown"). Nothing when Streamline was not loaded.
    dlss::shutdown();
    // The log lines still queued (log_queue.rs): the writer threads end with the process.
    crash::flush_logs();
    exit
}

/// Which schedules run on Bevy's `SingleThreadedExecutor` (#2059, #5237).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ScheduleExecutorMode {
    /// Every schedule in both the main app and `RenderApp` (default).
    All,
    /// Only `Update` (pre-#5237 baseline, for A/B measurement).
    UpdateOnly,
    /// Keep Bevy's default `MultiThreadedExecutor` on every schedule.
    Multi,
}

impl ScheduleExecutorMode {
    /// The mode the test aid `NVF_PLAY_TEST_UPDATE_EXECUTOR` asks for; `All` without it. A set
    /// variable is logged, and a value that is not a mode is warned about and read as `All`.
    fn from_env() -> Self {
        const VAR: &str = "NVF_PLAY_TEST_UPDATE_EXECUTOR";
        let val = std::env::var(VAR).ok();
        let mode = Self::from_env_val(val.as_deref());
        match val.as_deref() {
            Some(v) if Self::parse(v).is_some() => info!("{VAR}={v}: schedule executors {mode:?}"),
            Some(v) => warn!("{VAR}={v} is not one of all, update-only, multi: using all"),
            None => {}
        }
        mode
    }

    fn parse(val: &str) -> Option<Self> {
        match val {
            "all" => Some(Self::All),
            "update-only" => Some(Self::UpdateOnly),
            "multi" => Some(Self::Multi),
            _ => None,
        }
    }

    fn from_env_val(val: Option<&str>) -> Self {
        val.and_then(Self::parse).unwrap_or(Self::All)
    }
}

/// Puts every schedule of `world` on the single-threaded executor, except `keep_default`.
fn set_all_schedules_single_threaded(world: &mut World, keep_default: Option<bevy::ecs::schedule::InternedScheduleLabel>) {
    use bevy::ecs::schedule::ScheduleLabel;
    let extract_label = bevy::render::ExtractSchedule.intern();
    if let Some(mut schedules) = world.get_resource_mut::<bevy::ecs::schedule::Schedules>() {
        for (_, schedule) in schedules.iter_mut() {
            if Some(schedule.label()) == keep_default {
                continue;
            }
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
            if schedule.label() == extract_label {
                // `ExtractPlugin::build` sets `apply_final_deferred(false)` on the executor
                // so extract commands apply on the render thread (`RenderSystems::ExtractCommands`)
                // in parallel with the next main frame (`bevy_extract` `extract_plugin.rs`).
                // Replacing the executor resets that flag to `true`, so restore it.
                // `ExtractSchedule` is the only schedule that turns the flag off in Bevy 0.20.1
                // and the vendored crates.
                schedule.set_apply_final_deferred(false);
            }
        }
    }
}

struct SingleThreadedSchedulesPlugin(ScheduleExecutorMode);

impl Plugin for SingleThreadedSchedulesPlugin {
    fn build(&self, _app: &mut App) {}

    fn finish(&self, app: &mut App) {
        match self.0 {
            ScheduleExecutorMode::All => {
                set_all_schedules_single_threaded(app.world_mut(), None);
                if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
                    // The single-threaded executor runs every system on the thread that runs
                    // the schedule: the render thread, for the render sub-app. On macOS and iOS
                    // `create_surfaces` (in `Render`) has to run on the main thread and says so
                    // with a `NonSendMarker` (bevy_render `view/window/mod.rs`), which only the
                    // default executor honours, so `Render` keeps the default there. It is the
                    // only system pinned to the main thread in the render sub-app's schedules.
                    use bevy::ecs::schedule::ScheduleLabel;
                    let keep_default = cfg!(any(target_os = "macos", target_os = "ios")).then(|| bevy::render::Render.intern());
                    set_all_schedules_single_threaded(render.world_mut(), keep_default);
                }
            }
            ScheduleExecutorMode::UpdateOnly => {
                app.edit_schedule(Update, |s| {
                    s.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
                });
            }
            ScheduleExecutorMode::Multi => {}
        }
    }
}

/// `--load <name>`: read the save in full for the plugins opened and start at its place
/// (the world, cell, position, view, hour and weather of `args`); why not, when it cannot
/// be loaded.
fn start_from_save(name: &str, opened: &world::OpenedPlugins, args: &mut Args, saves: Option<&std::path::Path>) -> Result<nvf_play::save::PendingLoad, String> {
    // `--mo2` with the profile's own saves: a bare name is looked up in the profile's
    // folder for reading only (main, `saves_dir`); a path is used as given. Writes always
    // use NVForever's own folder: this config is never put in the app (maintainer decision
    // 2026-11-18).
    let cfg = match saves {
        Some(d) => nvf_play::save::SaveConfig::with_dir(Some(d.to_path_buf())),
        None => nvf_play::save::SaveConfig::default(),
    };
    let path = cfg.path_of(name)?;
    let plugins: Vec<fnv_save::PluginEntry> = opened.plugins.iter().map(|p| fnv_save::PluginEntry { name: p.name.clone(), size: p.file_size }).collect();
    let (mut header, body, order) = nvf_play::save::read_for_load(&path, &plugins).map_err(|e| format!("--load {name}: {e}"))?;
    // A save made with another load order: the place's FormIDs move to the current one; a
    // place in a plugin no longer loaded cannot be started in.
    if let Some(o) = &order {
        let pl = &mut header.place;
        for id in [&mut pl.world, &mut pl.interior].into_iter().flatten() {
            match o.remap.map(*id) {
                Some(n) => *id = n,
                None => return Err(format!("--load {name}: the save was made in 0x{id:08X} of {}, which is not loaded now", o.remap.plugin_of(*id).unwrap_or("a plugin"))),
            }
        }
    }
    let pl = &header.place;
    if let Some(w) = pl.world {
        args.world = format!("0x{w:08X}");
    }
    args.cell = match pl.interior {
        Some(c) => format!("0x{c:08X}"),
        None => format!("{},{}", (pl.feet[0] / fnv_world::CELL_SIZE).floor(), (pl.feet[1] / fnv_world::CELL_SIZE).floor()),
    };
    args.pos = Some(format!("{},{},{}", pl.feet[0], pl.feet[1], pl.feet[2] + nvf_play::player::EYE_HEIGHT));
    args.eye_height = 0.0;
    args.heading = pl.heading_deg;
    args.pitch = pl.pitch_deg;
    args.hour = Some(header.game_hour);
    args.sky_day = header.game_days_passed;
    if header.weather.is_some() && args.weather.is_none() {
        args.start_weather = header.weather.clone();
    }
    // Before the log is set up: straight to the output.
    eprintln!("load: {} ({}, level {}, {}): starting at {:?}", path.display(), header.player_name, header.level, header.location, pl);
    Ok(nvf_play::save::PendingLoad { path, body, order, code_mod_versions: header.codemods })
}

fn install_code_mods(
    app: &mut App,
    args: &Args,
    home: impl FnOnce() -> Option<fnv_install::EngineHome>,
) {
    if args.no_codemods {
        return;
    }
    let vfs = app.world().resource::<GameData>().vfs.clone();
    if let Some(mut launch) = nvf_play::codemods::Launch::discover(
        home().as_ref(), vfs, &args.plugins, args.codemod.as_deref(),
    ) {
        let bridge = app
            .world()
            .get_resource::<nvf_play::codemod_p2a::Phase2aBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase2a_bridge(bridge.clone());
        app.insert_resource(bridge);
        let bridge2b = app
            .world()
            .get_resource::<nvf_play::codemod_p2b::Phase2bBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase2b_bridge(bridge2b.clone());
        app.insert_resource(bridge2b);
        let bridge2b1 = app
            .world()
            .get_resource::<nvf_play::codemod_p2b1::Phase2b1Bridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase2b1_bridge(bridge2b1.clone());
        app.insert_resource(bridge2b1);
        let bridge2c = app
            .world()
            .get_resource::<nvf_play::codemod_p2c::Phase2cBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase2c_bridge(bridge2c.clone());
        app.insert_resource(bridge2c);
        let bridge2c1 = app
            .world()
            .get_resource::<nvf_play::codemod_p2c1::Phase2c1Bridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase2c1_bridge(bridge2c1.clone());
        app.insert_resource(bridge2c1);
        let bridge2d = app
            .world()
            .get_resource::<nvf_play::codemod_p2d::Phase2dBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase2d_bridge(bridge2d.clone());
        app.insert_resource(bridge2d);
        let bridge3b = app
            .world()
            .get_resource::<nvf_play::codemod_p3b::Phase3bBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase3b_bridge(bridge3b.clone());
        {
            let b3 = bridge3b.clone();
            if let Some(b2b) = app.world().get_resource::<nvf_play::codemod_p2b::Phase2bBridge>() {
                b2b.set_terrain_sculpt_provider(Some(std::sync::Arc::new(move |x, y, base_z| {
                    b3.evaluate_terrain_sculpt(x, y, base_z)
                })));
            }
        }
        app.insert_resource(bridge3b);
        app.add_plugins(codemod_world_builder::WorldBuilderPlugin);
        let bridge3c = app
            .world()
            .get_resource::<nvf_play::codemod_p3c::Phase3cBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase3c_bridge(bridge3c.clone());
        app.insert_resource(bridge3c);
        app.add_plugins(codemod_render_fx::CodemodRenderFxPlugin);
        let bridge3e = app
            .world()
            .get_resource::<nvf_play::codemod_p3e::Phase3eBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase3e_bridge(bridge3e.clone());
        app.insert_resource(bridge3e);
        app.add_plugins(codemod_anim_ik::CodemodAnimIkPlugin);
        let bridge3f = app
            .world()
            .get_resource::<nvf_play::codemod_p3f::Phase3fBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase3f_bridge(bridge3f.clone());
        app.insert_resource(bridge3f);
        app.add_plugins(codemod_ui_menus::CodemodUiMenusPlugin);
        let bridge3g = app
            .world()
            .get_resource::<nvf_play::codemod_p3g::Phase3gBridge>()
            .cloned()
            .unwrap_or_default();
        if let Some(b2b) = app.world().get_resource::<nvf_play::codemod_p2b::Phase2bBridge>() {
            b2b.set_phase3g_bridge(bridge3g.clone());
        }
        launch.set_phase3g_bridge(bridge3g.clone());
        app.insert_resource(bridge3g);
        let bridge3h = app
            .world()
            .get_resource::<nvf_play::codemod_p3h::Phase3hBridge>()
            .cloned()
            .unwrap_or_default();
        launch.set_phase3h_bridge(bridge3h.clone());
        app.insert_resource(bridge3h);
        app.add_plugins(codemod_world_sim::CodemodWorldSimPlugin);
        let bridge4a = app
            .world()
            .get_resource::<nvf_play::codemod_p4a::Phase4aBridge>()
            .cloned()
            .unwrap_or_default();
        if let Some(home) = fnv_install::EngineHome::user() {
            bridge4a.set_cache_root(home.cache_root.join("codemods").join("mods"));
        }
        launch.set_phase4a_bridge(bridge4a.clone());
        app.insert_resource(bridge4a);
        app.add_plugins(codemod_motion::CodemodMotionPlugin);
        app.add_plugins(codemod_rig::CodemodRigPlugin);
        codemod_visual::install(app, &mut launch);
        app.insert_resource(launch);
    }
}

/// The whole days a run starts on: the game's start clock (`--day`, else the plugins'), and
/// the sky's, which a save's day overrides. A save's day stays out of the start clock, which
/// only a new game takes (`Core::prepare` in residents.rs); a save that cannot be restored
/// plays no game at all, it opens the main menu [owner 2026-11-01, #1357].
fn start_days(day: Option<f32>, sky_day: Option<f32>, plugins: Option<f32>) -> (f32, f32) {
    let game = day.or(plugins).unwrap_or(0.0).floor();
    (game, sky_day.map_or(game, f32::floor))
}

/// The arguments handed to the next run (handoff.rs). Drop flags chosen by the save or
/// the window, and one-time lobby requests (with the co-op follower). An active host carries its lobby separately.
fn restart_args(args: &[String]) -> Vec<String> {
    const VALUED: &[&str] = &[
        "--load", "--load-refused", "--cell", "--pos", "--heading", "--pitch", "--hour", "--weather",
        #[cfg(any(test, debug_assertions, feature = "dev-aids"))]
        "--preview-weather",
        "--world", "--eye-height", "--size", "--window-at", "--handoff", "--host", "--join",
    ];
    let follower = args.iter().any(|arg| arg == "--pilot-follow");
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let name = a.split('=').next().unwrap_or(a);
        // `--pilot-follow` follows a lobby's host, so it goes with `--join` (which it needs).
        if a == "--new-game" || a == "--menu" || a == "--window-maximized" || a == "--pilot-follow" {
            i += 1;
            continue;
        }
        // These options require a pilot mode, which the successor no longer has.
        if follower && matches!(name, "--pilot-fast-voice" | "--pilot-low-render" | "--pilot-no-god" | "--pilot-save-load") {
            i += 1;
            continue;
        }
        if VALUED.contains(&name) || (follower && matches!(name, "--pilot-speed" | "--pilot-known")) {
            i += if a.contains('=') { 1 } else { 2 };
            continue;
        }
        out.push(a.clone());
        i += 1;
    }
    out
}

/// `--graphics`, or its default: vanilla for the test runs, whose pictures, timings and
/// expectations were made with it, the play default otherwise (graphics.rs).
fn graphics_preset(args: &Args) -> graphics::Preset {
    let test_run = args.screenshot.is_some() || args.timelapse.is_some() || args.frame_json.is_some() || args.run_seconds.is_some();
    args.graphics.unwrap_or(if test_run { graphics::Preset::Vanilla } else { graphics::PLAY_DEFAULT })
}

#[derive(Resource)]
struct StartPose {
    position: Vec3,
    heading: f32,
    pitch: f32,
    /// The game's field-of-view setting in degrees (see `vertical_fov`).
    fov: f32,
    overlay: bool,
    /// The camera is the player (`--play`).
    play: bool,
    /// Anti-aliasing samples of the main view (`--msaa`).
    msaa: Msaa,
}

/// Vertical field of view (radians) for the game's FOV setting (degrees): the setting is the
/// horizontal angle at a 4:3 aspect and the vertical angle stays fixed at every other aspect
/// ("Hor+"), so Bevy's vertical `fov` needs no update on resize [hypothesis; matched at 16:9
/// on four reference frames, docs/spec-notes/camera.md].
fn vertical_fov(setting_deg: f32) -> f32 {
    nvf_play::free_cam::vertical_fov(setting_deg)
}

fn setup(mut commands: Commands, start: Res<StartPose>) {
    let pos = game_to_bevy().transform_point(start.position);
    let (yaw, pitch) = (-start.heading.to_radians(), start.pitch.to_radians());
    let cam = commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: vertical_fov(start.fov),
            far: sky::OUTDOOR_FAR,
            near: 5.0,
            ..default()
        }),
        Transform::from_translation(pos).with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, pitch, 0.0)),
        FlyCam { yaw, pitch, speed: 800.0 },
        start.msaa,
        imagespace::ImageSpaceGrade::default(),
        sky::initial_fog(),
        // Water reads the depth of what lies behind it (water.rs).
        bevy::core_pipeline::prepass::DepthPrepass,
        // The world, the water (which the reflection camera leaves out), the player's
        // first-person arms and seen body, the impact decals (which need this
        // camera's prepass), JohnnyGuitar PreIS 3D camera overlays, and the volumetric clouds
        // (this camera alone marches them, #2991).
        bevy::camera::visibility::RenderLayers::from_layers(&[0, reflection::WATER_LAYER, sky::ARMS_LAYER, sky::BODY_LAYER, decals::DECAL_LAYER, camera_overlay::OVERLAY_PRE_IS_LAYER, volumetric_clouds::VOLUME_LAYER]),
        // On the current seamless doors place's slot (place_layers.rs).
        place_layers::SlotAware,
    )).id();
    if start.play {
        commands.entity(cam).insert(nvf_play::PlayerCamera);
    }
    // Hidden with --no-overlay; the settings page can show it.
    commands.spawn((
        Text::new(""),
        TextFont { font_size: FontSize::Px(14.0), ..default() },
        Node { position_type: PositionType::Absolute, top: Val::Px(8.0), left: Val::Px(8.0), ..default() },
        if start.overlay { Visibility::Inherited } else { Visibility::Hidden },
        Overlay,
    ));
}

#[allow(clippy::too_many_arguments)]
fn overlay(
    streamer: Res<Streamer>,
    models: Res<ModelCache>,
    terrain: Res<TerrainCache>,
    textures: Res<TextureCache>,
    sky: Res<sky::SkyState>,
    lod: Res<lod::LodState>,
    grass: Res<grass::GrassCache>,
    cam: Query<&GlobalTransform, With<FlyCam>>,
    mut text: Query<&mut Text, With<Overlay>>,
    mut buf: Local<String>,
    play_state: Option<Res<State<nvf_play::PlayState>>>,
    args: Res<Args>,
    counter: Option<Res<perf_overlay::FpsCounter>>,
) {
    if args.no_overlay {
        return;
    }
    let (Ok(cam), Ok(mut t)) = (cam.single(), text.single_mut()) else { return };
    let g = world::bevy_to_game(cam.translation());
    let c = fnv_world::cell_of(g.x, g.y);
    let s = &streamer.stats;
    buf.clear();
    buf.push_str(overlay_build_line(counter.is_none_or(|c| c.rows.version)));
    let _ = std::fmt::Write::write_fmt(
        &mut *buf,
        format_args!(
            "pos {:.0}, {:.0}, {:.0}  cell {},{}\ncells {} ({} loads, {:.0} ms total)  refs drawn {} (animated {})  disabled {}  not drawn {}  speedtree {}  no model {}  shapes {}\nmodels {} (failed {})  textures failed {}  terrain layers {}  quadrants without base {}  water {}  {}  lights {}  {}\n{}\n{}",
            g.x, g.y, g.z, c.0, c.1,
            streamer.loaded.len(), s.cells_loaded, s.load_ms,
            s.refs_drawn, s.refs_animated, s.refs_skipped_disabled, s.refs_skipped_type, s.refs_speedtree, s.refs_no_model, s.shapes,
            models.len(), models.failures.len(), textures.failures.len(), terrain.layers, terrain.quadrants_without_base,
            s.water_planes, lod.describe(), s.lights, grass.describe(), sky.describe(),
            if play_state.is_some() { nvf_play::HELP } else { "WASD/QE move  Shift fast  right-drag look  wheel speed  [ ] hour  F12 screenshot  Esc quit" },
        ),
    );
    if t.0 != *buf {
        t.0.clear();
        t.0.push_str(&buf);
    }
}

/// The text overlay's first line: the build's tag (`NVForever 0.9.2 (local build)`,
/// `nvf_build::tag`, the version and provenance the frame rate counter's version row shows)
/// while the settings page's Counter: version row is on, nothing while it is off [design:
/// #5092].
fn overlay_build_line(shown: bool) -> &'static str {
    static LINE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    if shown {
        LINE.get_or_init(|| format!("{}\n", nvf_build::tag()))
    } else {
        ""
    }
}

fn keys(
    input: nvf_play::pad::ActionButtons<KeyCode>,
    play_state: Option<Res<State<nvf_play::PlayState>>>,
    mut commands: Commands,
    (tweaks, bindings): (Option<Res<nvf_play::tweaks::TweakSettings>>, Option<Res<nvf_play::bindings::Bindings>>),
    mut hidden: Option<ResMut<nvf_play::free_cam::MenusHidden>>,
    mut held: Local<Option<(u8, bool, std::path::PathBuf)>>,
    live_tool: Option<Res<nvf_play::live_tool::LiveTool>>,
) {
    let input = input.snapshot();
    // A screenshot under the Shift Hides Menus tweak: the HUD goes for a few frames, the
    // picture is taken in the third, and the HUD comes back as it was (docs/design/tweaks.md).
    if let Some((frame, was, path)) = held.as_mut() {
        *frame += 1;
        if *frame == 3 {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
        }
        if *frame >= 6 {
            if let Some(h) = hidden.as_mut() {
                h.0 = *was;
            }
            *held = None;
        }
        return;
    }
    // With --play, Esc is nvf-play's: it opens the pause menu (Continue / Save / Load / Settings / Quit) or closes
    // the open menu, instead of quitting.
    if input.just_pressed(KeyCode::Escape) && play_state.is_none() {
        commands.write_message(AppExit::Success);
    }
    // The Screenshot binding (F12 unless the player rebinds it, Controls > Additional Features):
    // a shot in the home's screenshots folder at the first free number, through the write
    // guard. It went to the working folder unguarded, and the count restarted at 1 each
    // run, over the last run's shots [#1987].
    // Without the game's bindings (the viewer), F12.
    // Not while a live tool holds the controls (`nvf_play::live_tool`), as the other play
    // controls.
    let tool = live_tool.is_some_and(|t| t.holds());
    let shot = !tool && match bindings.as_deref() {
        Some(b) => nvf_play::bindings::binding_just_pressed(Some(b), nvf_play::bindings::Control::Screenshot, |k| input.just_pressed(k), |_| false),
        None => input.just_pressed(KeyCode::F12),
    };
    if shot {
        let dir = fnv_install::EngineHome::user().map_or_else(|| std::path::PathBuf::from("."), |h| h.screenshots());
        let path = fnv_install::first_unused(&dir, "nvforever-", "png");
        let ready = fnv_install::guard_write(&path, None)
            .map_err(|e| e.to_string())
            .and_then(|()| std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display())));
        let shift = input.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        match ready {
            Ok(()) => {
                info!("screenshot: {}", path.display());
                match hidden.as_mut().filter(|_| shift && tweaks.as_ref().is_some_and(|t| t.shift_screenshot_hides)) {
                    Some(h) => {
                        *held = Some((0, h.0, path));
                        h.0 = true;
                    }
                    None => {
                        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
                    }
                }
            }
            Err(e) => warn!("screenshot not taken: {e}"),
        }
    }
}

/// The lab's frame document: where the image is and how it was made.
/// `--play`: one clock. The game's GameHour starts at the sky's hour (`--hour`); from
/// then on the sky shows the game's time of day, which the simulation advances at the
/// TimeScale global. An hour set by hand (the `[` and `]` keys) becomes the game's. The
/// time-lapse test aid (`--time-scale`) keeps the sky's own clock, and so does
/// `--still-sky` (the settings page switches it while the game runs).
/// The weather scripts ask for (SetWeather, ForceWeather, ReleaseWeatherOverride;
/// `fnv_game::weather`), and back to the scripts the weather shown (IsRaining,
/// GetIsCurrentWeather).
fn script_weather(mut script: Option<ResMut<nvf_play::script::ScriptState>>, world: Option<Res<nvf_play::PlayWorld>>, mut sky: ResMut<sky::SkyState>) {
    let Some(rt) = script.as_deref_mut().and_then(|s| s.rt.as_mut()) else { return };
    let g = &mut rt.game;
    if let Some(r) = g.take_weather_request() {
        match world.as_deref().and_then(|w| fnv_world::sky::weather(w.lo, w.schema, r.weather.0).map(|wt| (w, wt))) {
            Some((w, wt)) => {
                let adapters = fnv_world::imagespace::weather_adapters(w.lo, w.schema, &wt).map(|id| id.and_then(|id| fnv_world::imagespace::adapter(w.lo, w.schema, id)));
                sky.script_weather(wt, adapters, r.instant, r.hold);
            }
            None => warn!("weather: a script asked for {}, which is not a weather", g.data.name(r.weather)),
        }
    }
    if g.take_weather_release() {
        sky.release_script_weather();
    }
    report_script_weather(g, &sky);
    // The scripts' wind and lightning (SetWindDirection, TriggerLightningFX;
    // `fnv_game::nvse_jip12`); their climate and moons: `worldspace::script_sky`.
    let wind = g.script_wind();
    if sky.script_wind != wind {
        sky.script_wind = wind;
    }
    if g.take_lightning() {
        sky.lightning_request = true;
    }
}

/// Publish a confirmed sky observation even when it matches the game's cold-start seed.
fn report_script_weather(g: &mut fnv_game::Game<'_>, sky: &sky::SkyState) {
    let (shown, raining) = (fnv_sim::FormId(sky.weather.form_id), sky.raining());
    g.set_shown_weather(shown, raining);
    // During an active fade, sync `Game::weather.outgoing` to `SkyState::prev` so 3-way
    // mid-fade switches (`A -> B -> C` while `fade < 0.5`, where `SkyState::fade_to` keeps
    // `A` as the outgoing sky) report the actual outgoing form; once settled
    // (`sky.prev.is_none()`), the last outgoing form is retained [hypothesis:
    // `docs/handoff/observer-checks/5483-climate-control-weather.md`; design: #5483].
    if let Some(prev) = sky.prev.as_ref() {
        g.weather.outgoing = Some(fnv_sim::FormId(prev.form_id));
    }
    // Progress changes even while the shown form and stable-rain flag do not.
    g.set_shown_weather_sample(sky.fade, sky.weather.classification, sky.prev.is_none());
}

pub(crate) fn sky_follows_game(mut sim: ResMut<nvf_play::sim::SimState>, mut sky: ResMut<sky::SkyState>, args: Res<Args>, mut shown: Local<Option<f32>>, hold: Option<ResMut<nvf_play::pipboy::data::travel::WeatherHold>>) {
    // A short fast travel under the player's Improved Weather tweak keeps the weather.
    if let Some(mut h) = hold.filter(|h| h.0) {
        h.0 = false;
        sky.keep_weather_once();
    }
    // The weather lists' gating globals as the scripts set them (VStoryEventHooverDamBattleStarted).
    for id in sky.gate_globals() {
        if let Ok(v) = sim.world.global(fnv_sim::FormId(id)) {
            sky.set_live_global(id, v);
        }
    }
    if sky.time_scale > 0.0 || args.still_sky || sky.is_previewing_hour() {
        return;
    }
    // The New Game sky follows the calendar. Script startup applies any
    // explicit launch components after the opening quest's initial script.
    let set_by_hand = shown.map_or_else(|| !args.new_game, |h| (h - sky.hour).abs() > 1e-4);
    if set_by_hand {
        if let Some((id, _)) = sim.world.forms.global_by_edid(fnv_sim::clock::GAME_HOUR) {
            if let Err(e) = sim.world.set_global(id, sky.hour) {
                warn!("game clock: {e}");
            }
        }
    } else if let Ok(c) = sim.world.calendar() {
        sky.follow_game_clock(c.hour, c.days_passed);
    }
    // The clouds' time jumps read the date, which turns at midnight (#7797): noted on the
    // frames the sky follows or sets the game clock (not while the time-lapse, a still sky or
    // an hour preview holds the sky), the hand-set first frame of a run included.
    if let Ok(c) = sim.world.calendar() {
        sky.note_calendar(&c, sim.world.instance_id());
    }
    *shown = Some(sky.hour);
}

fn write_frame_json(out: &std::path::Path, image: &std::path::Path, args: &Args, sky: &sky::SkyState) -> std::io::Result<()> {
    let abs = std::path::absolute(image)?;
    let doc = serde_json::json!({
        "schema": "fnv.frame/1",
        "image": abs.to_string_lossy(),
        "size": args.size,
        "camera": {"pos": args.pos, "eye_height": args.eye_height, "heading": args.heading, "pitch": args.pitch, "fov": args.fov},
        "world": args.world,
        "hour": sky.hour,
        "weather": sky.weather.edid,
    });
    fnv_install::guard_write(out, None).map_err(std::io::Error::other)?;
    if let Some(dir) = out.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(out, serde_json::to_vec_pretty(&doc)?)
}

/// With --time-scale: the clock starts once the cells around the start are loaded; then
/// one log line per whole game hour, and with --timelapse a screenshot every
/// --timelapse-step game minutes.
#[allow(clippy::too_many_arguments)]
fn timelapse(
    mut last: Local<Option<i32>>,
    mut seen: Local<u32>,
    mut last_slot: Local<Option<i64>>,
    mut frames: Local<u32>,
    mut sky: ResMut<sky::SkyState>,
    streamer: Res<Streamer>,
    args: Res<Args>,
    mut commands: Commands,
) {
    if sky.time_scale <= 0.0 || sky.interior.is_some() || sky.is_previewing_hour() {
        return;
    }
    if !sky.clock_running {
        let side = (2 * streamer.radius + 1) as usize;
        if streamer.loaded.len() >= side * side {
            sky.clock_running = true;
            info!("time-lapse starts: {}", sky.sample());
        }
        return;
    }
    if let Some(dir) = &args.timelapse {
        // Slots of --timelapse-step minutes from midnight; the hour wraps at 24, so a change
        // of slot (not an increase) marks a new frame. Waits for the first slot boundary.
        let step = args.timelapse_step.max(0.5) as f64;
        let slot = (sky.hour as f64 * 60.0 / step).floor() as i64;
        if *last_slot != Some(slot) {
            if last_slot.is_some() {
                *frames += 1;
                let minutes = (slot as f64 * step).round() as i64;
                let name = format!("{:04}_{:02}{:02}.png", *frames, minutes / 60 % 24, minutes % 60);
                commands.spawn(Screenshot::primary_window()).observe(save_to_disk(dir.join(name)));
            }
            *last_slot = Some(slot);
        }
    }
    let hour = sky.hour.floor() as i32;
    if *last == Some(hour) {
        return;
    }
    let first = last.is_none();
    *last = Some(hour);
    if first {
        return; // Wait for the first whole hour.
    }
    *seen += 1;
    info!("time-lapse {}  ({} hours passed)", sky.sample(), *seen);
}

/// The `--run-seconds` limit's clocks: the virtual and the real one, and how long the
/// world test aids were held back (`nvf_play::pause::WorldAidClock`).
type RunClocks<'w> = (Res<'w, Time<Virtual>>, Res<'w, Time<Real>>, Option<Res<'w, nvf_play::pause::WorldAidClock>>, Option<Res<'w, nvf_play::loading::Loading>>);

/// Time spent advancing single clips (animated models; actors are timed by
/// `locomotion::ActorAnimCost`), for the `--run-seconds` summary.
#[derive(Resource, Default)]
struct AnimCost {
    total: std::time::Duration,
    frames: u32,
    /// Clips advanced, summed over frames, and the most at once.
    clip_frames: u64,
    peak: usize,
    /// Nodes switched between shown and hidden by the clips' visibility tracks (`Playing::show`).
    switched: u64,
}

fn advance_animations(
    time: Res<Time>,
    // A full-detail ring copy's idle stays still while its cell is hidden (full_detail.rs).
    playing: Query<&mut nvf_assets::anim_play::Playing, Without<full_detail::RingDormant>>,
    transforms: Query<&mut Transform>,
    visibility: Query<&mut Visibility>,
    mut cost: ResMut<AnimCost>,
) {
    let t0 = std::time::Instant::now();
    let n = playing.iter().len();
    cost.switched += nvf_assets::anim_play::advance_instances(time, playing, transforms, visibility) as u64;
    cost.total += t0.elapsed();
    cost.frames += 1;
    cost.clip_frames += n as u64;
    cost.peak = cost.peak.max(n);
}

/// --screenshot: wait for the cells around the start and for pipelines and textures, save,
/// exit.
#[allow(clippy::too_many_arguments)]
fn screenshot_and_exit(
    mut frames: Local<u32>,
    mut elapsed: Local<f32>,
    mut ready_at: Local<Option<f32>>,
    time: Res<Time>,
    args: Res<Args>,
    streamer: Res<Streamer>,
    models: Res<ModelCache>,
    textures: Res<TextureCache>,
    sky: Res<sky::SkyState>,
    lod: Res<lod::LodState>,
    mut commands: Commands,
) {
    *frames += 1;
    *elapsed += time.delta_secs();
    let side = (2 * streamer.radius + 1) as usize;
    let want = if streamer.interior.is_some() { 1 } else { side * side };
    if ready_at.is_none() && streamer.loaded.len() >= want && lod.gen_pending() == 0 {
        *ready_at = Some(*elapsed);
        let s = &streamer.stats;
        info!(
            "cells loaded in {:.2}s ({:.0} ms loading): refs drawn {} (animated {}, doors {}, with named sequences {}, posed {}), disabled {}, not drawn {} {:?}, no model {} (error markers {}), shapes {}",
            *elapsed, s.load_ms, s.refs_drawn, s.refs_animated, s.refs_doors, s.refs_group_rigs, s.refs_posed, s.refs_skipped_disabled, s.refs_skipped_type, s.skipped_types, s.refs_no_model, s.refs_error_marker, s.shapes
        );
    }
    let Some(r) = *ready_at else { return };
    // Pipelines compile during the first seconds; give them time after the last load.
    if *frames < 10_000 && *elapsed >= r + args.screenshot_delay.max(0.0) {
        if let Some(path) = &args.screenshot {
            for f in models.failures.iter().take(20) {
                warn!("model: {f}");
            }
            for f in textures.failures.iter().take(20) {
                warn!("texture: {f}");
            }
            info!("models failed {}, textures failed {}", models.failures.len(), textures.failures.len());
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path.clone()));
            if let Some(fj) = &args.frame_json {
                if let Err(e) = write_frame_json(fj, path, &args, &sky) {
                    error!("frame json {}: {e}", fj.display());
                }
            }
        }
        *frames = 10_000;
        *ready_at = Some(*elapsed);
    } else if *frames >= 10_000 && *elapsed >= r + 3.0 {
        commands.write_message(AppExit::Success);
    }
}

#[cfg(test)]
mod codemod_args_tests;

#[cfg(test)]
mod tests {
    use super::{restart_args, start_days, vertical_fov, with_default_mode, with_schemas_beside, Args};
    use clap::Parser;

    fn parse(a: &[&str]) -> Args {
        let line: Vec<String> = std::iter::once("nvforever").chain(a.iter().copied()).map(String::from).collect();
        Args::try_parse_from(with_default_mode(line)).unwrap()
    }

    /// #5092: the text overlay starts with the build's tag while the version row is on.
    #[test]
    fn the_text_overlay_names_the_build_while_the_version_row_is_on() {
        assert_eq!(super::overlay_build_line(true), format!("{}\n", nvf_build::tag()));
        assert!(super::overlay_build_line(true).starts_with(&format!("NVForever {} (", nvf_build::describe())));
        assert_eq!(super::overlay_build_line(false), "");
    }

    /// #5135: `--graphics-only`'s help names every key it takes (graphics.rs `KEYS`).
    #[test]
    fn graphics_only_help_names_every_key() {
        use clap::CommandFactory;
        let command = Args::command();
        let arg = command.get_arguments().find(|a| a.get_id() == "graphics_only").expect("--graphics-only");
        let help = arg.get_long_help().or(arg.get_help()).expect("its help").to_string();
        let words: Vec<&str> = help.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).collect();
        for key in crate::graphics::KEYS {
            assert!(words.contains(&key), "{key} is not in --graphics-only's help: {help}");
        }
    }

    #[test]
    fn dlss_model_takes_default_or_a_preset() {
        use crate::upscaler::DlssModel;
        assert_eq!(parse(&[]).dlss_model, None, "not given: the default model, the INI's in normal play");
        for (name, model) in [("default", DlssModel::Default), ("j", DlssModel::J), ("k", DlssModel::K), ("l", DlssModel::L), ("m", DlssModel::M)] {
            assert_eq!(parse(&["--dlss-model", name]).dlss_model, Some(model), "{name}");
        }
        assert_eq!(parse(&["--dlss-model=l"]).dlss_model, Some(DlssModel::L));
        let line = |m: &str| with_default_mode(["nvforever", "--dlss-model", m].map(String::from).to_vec());
        assert!(Args::try_parse_from(line("a")).is_err(), "removed presets are not offered");
        assert!(Args::try_parse_from(line("n")).is_err());
    }

    #[test]
    fn no_arguments_open_the_main_menu() {
        for a in [&[][..], &["--data", "D"], &["--data=D", "--run-seconds", "20", "--size", "1600x900", "--no-music"]] {
            let args = parse(a);
            assert!(args.play && args.menu && !args.explore, "{a:?}");
            assert!(args.host.is_none() && args.join.is_none(), "{a:?}");
        }
    }

    #[test]
    fn coop_cli_requires_an_explicit_host_or_join() {
        assert_eq!(parse(&["--host", "1"]).host, Some(1));
        assert_eq!(parse(&["--host", "65535"]).host, Some(65535));
        assert_eq!(parse(&["--join=127.0.0.1:47960"]).join.as_deref(), Some("127.0.0.1:47960"));
        for flags in [
            &["--host=0"][..],
            &["--host=65536"],
            &["--host=47960", "--join=127.0.0.1"],
            &["--host=47960", "--split"],
            &["--join=127.0.0.1", "--split"],
            &["--host=47960", "--split-p2=session"],
            &["--join=127.0.0.1", "--split-p2=session"],
        ] {
            assert!(Args::try_parse_from(["nvforever", "--play"].into_iter().chain(flags.iter().copied())).is_err(), "{flags:?}");
        }
        for flags in [["--host", "47960"].as_slice(), ["--join=127.0.0.1:47960"].as_slice()] {
            let args: Vec<String> = ["--play"].into_iter().chain(flags.iter().copied()).map(String::from).collect();
            assert_eq!(restart_args(&args), ["--play"]);
        }
    }

    #[cfg(windows)]
    #[test]
    fn console_is_opt_in_and_survives_a_handoff() {
        assert!(!parse(&[]).console);
        let args = parse(&["--console"]);
        assert!(args.console && args.play && args.menu);
        assert!(!parse(&["--cell", "--console"]).console);

        let restart = restart_args(&["--console".into(), "--play".into(), "--menu".into()]);
        assert_eq!(restart, ["--console", "--play"]);
    }

    /// `--ambient-occlusion` alone means Quality, `=performance` the cheaper level; the value
    /// needs its `=`, as `--sun-shadows`'s.
    #[test]
    fn ambient_occlusion_takes_an_optional_level() {
        use crate::ssao::AoLevel;
        assert_eq!(parse(&["--cell", "Goodsprings"]).ambient_occlusion, None);
        assert_eq!(parse(&["--ambient-occlusion", "--cell", "Goodsprings"]).ambient_occlusion, Some(AoLevel::Quality));
        assert_eq!(parse(&["--ambient-occlusion=performance"]).ambient_occlusion, Some(AoLevel::Performance));
        assert_eq!(parse(&["--ambient-occlusion=quality", "--graphics", "vanilla"]).ambient_occlusion, Some(AoLevel::Quality));
    }

    /// `--sun-shadows` alone still means the default mode (Quality); `=performance` the
    /// cheaper one; the value needs its `=`, so a following argument is never taken for it.
    #[test]
    fn sun_shadows_take_an_optional_mode() {
        use crate::shadow_rate::SunShadowMode;
        assert_eq!(parse(&["--cell", "Goodsprings"]).sun_shadows, None);
        assert_eq!(parse(&["--sun-shadows", "--cell", "Goodsprings"]).sun_shadows, Some(SunShadowMode::Quality));
        assert_eq!(parse(&["--sun-shadows=performance"]).sun_shadows, Some(SunShadowMode::Performance));
        assert_eq!(parse(&["--sun-shadows=quality"]).sun_shadows, Some(SunShadowMode::Quality));
    }

    #[test]
    fn world_and_mode_arguments_keep_their_meaning() {
        let args = parse(&["--cell", "Goodsprings"]);
        assert!(!args.play && !args.menu && !args.explore);
        assert_eq!(args.cell, "Goodsprings");
        let args = parse(&["--pos=-1,2,3"]);
        assert!(!args.play && !args.menu);
        let args = parse(&["--explore"]);
        assert!(args.explore && !args.play && !args.menu);
        let args = parse(&["--cell", "Goodsprings", "--play"]);
        assert!(args.play && !args.menu);
        let args = parse(&["--play", "--new-game"]);
        assert!(args.play && args.new_game && !args.menu);
        let args = parse(&["--play", "--load", "quicksave"]);
        assert!(args.play && !args.menu && args.load.is_some());
        let args = parse(&["--play", "--menu"]);
        assert!(args.play && args.menu);
        assert!(Args::try_parse_from(["nvforever", "--explore", "--play"]).is_err());
    }

    #[test]
    fn a_refused_load_is_told_on_the_main_menu_only() {
        assert_eq!(parse(&["--play", "--menu", "--load-refused=old: why"]).load_refused.as_deref(), Some("old: why"));
        assert!(Args::try_parse_from(["nvforever", "--play", "--load-refused=old: why"]).is_err());
    }

    #[test]
    fn itr_weather_bridge_confirms_the_matching_seed_before_the_first_change() {
        use bevy::prelude::{App, Update};
        use fnv_game::weather::NV_DEFAULT_WEATHER;
        use nvf_play::script::ScriptState;

        // The game seeds NVDefaultWeather when the authored load order contains it.
        let record = |sig: &[u8], flags: u32, id: u32, payload: &[u8]| {
            [
                sig, &(payload.len() as u32).to_le_bytes(), &flags.to_le_bytes(),
                &id.to_le_bytes(), &[0; 4], &15u16.to_le_bytes(), &[0; 2], payload,
            ].concat()
        };
        let header = [
            b"HEDR".as_slice(), &12u16.to_le_bytes(), &1.34f32.to_le_bytes(),
            &0i32.to_le_bytes(), &0x800u32.to_le_bytes(),
        ].concat();
        let mut bytes = record(b"TES4", 1, 0, &header);
        const NEXT: u32 = 0x0012_37D7;
        let mut weathers = record(b"WTHR", 0, NV_DEFAULT_WEATHER.0, &[]);
        weathers.extend(record(b"WTHR", 0, NEXT, &[]));
        bytes.extend([
            b"GRUP".as_slice(), &((24 + weathers.len()) as u32).to_le_bytes(), b"WTHR",
            &0i32.to_le_bytes(), &[0; 8], &weathers,
        ].concat());
        let plugin = fnv_esm::Plugin::parse(&bytes, "WeatherFixture.esm".into()).unwrap();
        let mut script = ScriptState::over_plugins(&[plugin]);
        let game = &mut script.rt.as_mut().unwrap().game;
        let mut sky = crate::sky::authored_session_sky();
        sky.weather.form_id = NV_DEFAULT_WEATHER.0;
        sky.weather.classification = 1;
        sky.prev = None;
        sky.fade = 1.0;
        assert_eq!(game.weather.shown, Some(NV_DEFAULT_WEATHER));
        assert_eq!(game.weather.raining, sky.raining());
        game.run_source(r#"SetEventHandler "ITR:OnWeatherChange" (Begin Function {ref oldWeather, ref newWeather}
PrintC "%i|%i" oldWeather newWeather
End)"#, Default::default()).unwrap();

        let mut app = App::new();
        app.insert_resource(script)
            .insert_resource(sky)
            .add_systems(Update, super::script_weather);
        app.update();
        {
            let mut script = app.world_mut().resource_mut::<ScriptState>();
            let game = &mut script.rt.as_mut().unwrap().game;
            game.tick();
            assert!(game.console_out.is_empty());
        }
        app.world_mut().resource_mut::<crate::sky::SkyState>().weather.form_id = NEXT;
        app.update();
        app.update();
        let mut script = app.world_mut().resource_mut::<ScriptState>();
        let game = &mut script.rt.as_mut().unwrap().game;
        game.tick();
        assert_eq!(game.console_out, ["00064609|001237D7"]);
    }

    #[test]
    fn a_saves_day_starts_the_sky_and_not_the_game() {
        // A save's day, over --day for the sky, never in the game's start clock (#1607).
        assert_eq!(start_days(None, Some(25.375), Some(5.0)), (5.0, 25.0));
        assert_eq!(start_days(Some(30.0), Some(25.375), Some(5.0)), (30.0, 25.0));
        // A save without the day, and a new game: both on --day, else the plugins' day.
        assert_eq!(start_days(Some(30.5), None, Some(5.0)), (30.0, 30.0));
        assert_eq!(start_days(None, None, Some(5.5)), (5.0, 5.0));
        assert_eq!(start_days(None, None, None), (0.0, 0.0));
    }

    #[test]
    fn schemas_beside_the_program() {
        let dir = std::env::temp_dir().join(format!("nvf-schemas-beside-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("schemas/fnv")).unwrap();
        let line = with_schemas_beside(vec!["nvforever".into()], &dir);
        assert_eq!(line, ["nvforever".to_string(), "--esm-schema".into(), dir.join("schemas/fnv").display().to_string()]);
        let given = vec!["nvforever".to_string(), "--esm-schema=X".into()];
        assert_eq!(with_schemas_beside(given.clone(), &dir), given);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_restart_for_a_load_drops_what_the_save_decides() {
        let a: Vec<String> = ["--data", "D", "--cell", "Goodsprings", "--play", "--menu", "--pos=-1,2,3", "--new-game", "--hour", "9", "--preview-weather=Rain", "--no-music", "--load", "old", "--load-refused=old: why", "--size", "1600x900", "--window-at=-8,0", "--window-maximized", "--handoff", "f"].map(String::from).to_vec();
        assert_eq!(restart_args(&a), ["--data", "D", "--play", "--no-music"]);
    }

    #[test]
    fn a_restart_drops_the_co_op_follower_with_its_lobby() {
        let a: Vec<String> = ["--play", "--join", "127.0.0.1:47990", "--pilot-follow", "--pilot-minutes", "22",
            "--pilot-speed", "2", "--pilot-low-render", "--pilot-fast-voice", "--no-voice", "--pilot-known=known.json",
            "--pilot-no-god", "--pilot-save-load"].map(String::from).to_vec();
        assert_eq!(restart_args(&a), ["--play", "--pilot-minutes", "22", "--no-voice"]);
    }

    #[test]
    fn fov_setting_is_horizontal_at_4_3() {
        let v = vertical_fov(75.0);
        let horizontal = |aspect: f32| 2.0 * ((v / 2.0).tan() * aspect).atan().to_degrees();
        assert!((horizontal(4.0 / 3.0) - 75.0).abs() < 1e-3);
        assert!((v.to_degrees() - 59.84).abs() < 0.01);
        // The 16:9 angle the reference frames matched (docs/spec-notes/camera.md).
        assert!((horizontal(16.0 / 9.0) - 91.31).abs() < 0.01);
    }

    #[test]
    fn schedule_executor_mode_parses_test_aid() {
        use super::ScheduleExecutorMode;
        assert_eq!(ScheduleExecutorMode::from_env_val(None), ScheduleExecutorMode::All);
        assert_eq!(ScheduleExecutorMode::from_env_val(Some("all")), ScheduleExecutorMode::All);
        assert_eq!(ScheduleExecutorMode::from_env_val(Some("update-only")), ScheduleExecutorMode::UpdateOnly);
        assert_eq!(ScheduleExecutorMode::from_env_val(Some("multi")), ScheduleExecutorMode::Multi);
        // A value that is not a mode is read as the default (and warned about by `from_env`).
        assert_eq!(ScheduleExecutorMode::parse("bogus"), None);
        assert_eq!(ScheduleExecutorMode::from_env_val(Some("bogus")), ScheduleExecutorMode::All);
    }

    /// The compute pool for the executor tests, and whether it has a worker thread.
    ///
    /// The executor tests tell the two executors apart by the thread a system ran on, not by
    /// timing: the single-threaded executor runs every system on the thread that runs the
    /// schedule, while Bevy's multi-threaded executor hands every `Send` system to the pool's
    /// workers and never runs one on that thread (bevy_ecs 0.20.1
    /// `schedule/executor/multi_threaded.rs`, `spawn_system_task` and its
    /// `scope_with_executor(false, ..)`; bevy_tasks 0.20.1 `task_pool.rs`: the calling thread
    /// ticks the pool's own queue only when the pool has no threads). The systems return at
    /// once, so a busy pool only delays them; nothing spins. The pool is one for the whole test
    /// binary, and another test may have made it first.
    fn pool_has_workers() -> bool {
        let pool = bevy::tasks::ComputeTaskPool::get_or_init(|| bevy::tasks::TaskPoolBuilder::new().num_threads(2).build());
        if pool.thread_num() == 0 {
            eprintln!("the compute pool has no worker: the checks that a schedule kept the multi-threaded executor are left out");
        }
        pool.thread_num() > 0
    }

    type Threads = std::sync::Arc<std::sync::Mutex<Vec<std::thread::ThreadId>>>;

    /// A system that records the thread it ran on in `threads`.
    fn record_thread(threads: Threads) -> impl FnMut() + Send + Sync + 'static {
        move || threads.lock().unwrap().push(std::thread::current().id())
    }

    /// Whether the one system recorded in `threads` ran on `caller` (so its schedule ran on the
    /// single-threaded executor) rather than on a pool worker (the multi-threaded one).
    fn ran_on(threads: &Threads, caller: std::thread::ThreadId) -> bool {
        let tids = threads.lock().unwrap();
        assert_eq!(tids.len(), 1, "the schedule's system must run exactly once, got {tids:?}");
        tids[0] == caller
    }

    #[test]
    fn schedule_executor_modes_multi_and_update_only_leave_the_default() {
        use super::{ScheduleExecutorMode, SingleThreadedSchedulesPlugin};
        use bevy::prelude::*;
        use bevy::render::{Render, RenderApp};

        if !pool_has_workers() {
            return;
        }
        let caller = std::thread::current().id();

        for mode in [ScheduleExecutorMode::Multi, ScheduleExecutorMode::UpdateOnly] {
            let update = Threads::default();
            let post_update = Threads::default();
            let render_threads = Threads::default();

            let mut app = App::new();
            app.init_schedule(Update);
            app.init_schedule(PostUpdate);
            app.add_systems(Update, record_thread(update.clone()));
            app.add_systems(PostUpdate, record_thread(post_update.clone()));

            let mut render = bevy::app::SubApp::new();
            render.init_schedule(Render);
            render.add_systems(Render, record_thread(render_threads.clone()));
            app.insert_sub_app(RenderApp, render);
            app.add_plugins(SingleThreadedSchedulesPlugin(mode));
            app.finish();

            app.world_mut().run_schedule(Update);
            app.world_mut().run_schedule(PostUpdate);
            app.sub_app_mut(RenderApp).world_mut().run_schedule(Render);

            if mode == ScheduleExecutorMode::Multi {
                // The control: under Bevy's default the system in `Update` runs on a pool worker.
                // `All` and `UpdateOnly` cannot pass this.
                assert!(!ran_on(&update, caller), "Multi: Update must keep the multi-threaded executor");
            } else {
                assert!(ran_on(&update, caller), "UpdateOnly: Update must run on the calling thread");
            }
            assert!(!ran_on(&post_update, caller), "{mode:?}: PostUpdate must keep the multi-threaded executor");
            assert!(!ran_on(&render_threads, caller), "{mode:?}: Render must keep the multi-threaded executor");
        }
    }

    #[test]
    fn single_threaded_schedules_plugin_covers_main_and_render_apps() {
        use super::{ScheduleExecutorMode, SingleThreadedSchedulesPlugin};
        use bevy::ecs::schedule::ScheduleLabel;
        use bevy::prelude::*;
        use bevy::render::{ExtractSchedule, Render, RenderApp, renderer::RenderGraph};
        use std::sync::{Arc, Mutex};

        #[derive(Resource)]
        struct Extracted;

        // With `All`, systems across main and render schedules run on the calling thread even
        // when `ComputeTaskPool` has worker threads, and `ExtractSchedule` keeps
        // `apply_final_deferred(false)` so extract commands stay deferred for the render thread.
        // On macOS and iOS `Render` keeps Bevy's default (its own test below), so it is left
        // out of this one there.
        pool_has_workers();
        let render_labels = if cfg!(any(target_os = "macos", target_os = "ios")) { vec![RenderGraph.intern()] } else { vec![Render.intern(), RenderGraph.intern()] };
        let caller = std::thread::current().id();
        let seen = Arc::new(Mutex::new(Vec::new()));

        let mut app = App::new();
        app.init_schedule(First);
        app.init_schedule(Update);
        app.init_schedule(PostUpdate);
        for label in [First.intern(), Update.intern(), PostUpdate.intern()] {
            let s = seen.clone();
            app.add_systems(label, move || s.lock().unwrap().push(std::thread::current().id()));
        }

        let mut render = bevy::app::SubApp::new();
        let mut extract = Schedule::new(ExtractSchedule);
        extract.set_apply_final_deferred(false);
        render.add_schedule(extract);
        render.init_schedule(Render);
        render.init_schedule(RenderGraph);
        let s = seen.clone();
        render.add_systems(ExtractSchedule, move |mut commands: Commands| {
            s.lock().unwrap().push(std::thread::current().id());
            commands.insert_resource(Extracted);
        });
        for &label in &render_labels {
            let s = seen.clone();
            render.add_systems(label, move || s.lock().unwrap().push(std::thread::current().id()));
        }
        app.insert_sub_app(RenderApp, render);
        app.add_plugins(SingleThreadedSchedulesPlugin(ScheduleExecutorMode::All));
        app.finish();

        for label in [First.intern(), Update.intern(), PostUpdate.intern()] {
            app.world_mut().run_schedule(label);
        }
        let render_world = app.sub_app_mut(RenderApp).world_mut();
        render_world.run_schedule(ExtractSchedule);
        assert!(
            !render_world.contains_resource::<Extracted>(),
            "ExtractSchedule must keep apply_final_deferred(false) after switching executors"
        );
        render_world.resource_scope(|w, mut schedules: Mut<Schedules>| {
            schedules.get_mut(ExtractSchedule).unwrap().apply_deferred(w);
        });
        assert!(render_world.contains_resource::<Extracted>());
        render_world.run_schedule(Render);
        render_world.run_schedule(RenderGraph);

        let tids = seen.lock().unwrap();
        assert_eq!(tids.len(), 4 + render_labels.len());
        assert!(tids.iter().all(|&id| id == caller), "expected every schedule on caller thread {caller:?}, got {tids:?}");
    }

    #[test]
    fn a_schedule_named_to_keep_the_default_is_left_alone() {
        // What macOS and iOS ask for `Render` (`SingleThreadedSchedulesPlugin::finish`), with
        // the label passed in so that every platform runs it.
        use super::set_all_schedules_single_threaded;
        use bevy::ecs::schedule::ScheduleLabel;
        use bevy::render::{Render, renderer::RenderGraph};

        let has_workers = pool_has_workers();
        let caller = std::thread::current().id();
        let kept = Threads::default();
        let switched = Threads::default();

        let mut render = bevy::app::SubApp::new();
        render.init_schedule(Render);
        render.init_schedule(RenderGraph);
        render.add_systems(Render, record_thread(kept.clone()));
        render.add_systems(RenderGraph, record_thread(switched.clone()));
        set_all_schedules_single_threaded(render.world_mut(), Some(Render.intern()));

        render.world_mut().run_schedule(RenderGraph);
        assert!(ran_on(&switched, caller), "RenderGraph must run on the calling thread");
        if has_workers {
            render.world_mut().run_schedule(Render);
            assert!(!ran_on(&kept, caller), "Render, named to keep the default, must keep the multi-threaded executor");
        }
    }
}

#[cfg(test)]
mod mesh_blend_shader_tests;

// A dev-dependency only for its feature (Cargo.toml, #6725): it keeps `-p nvforever --lib`
// on the whole workspace's feature set.
#[cfg(test)]
use bevy_winit as _;

/// Serialize test fixtures that save and restore process-wide mod file roots.
#[cfg(test)]
static MOD_FILE_ROOTS_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
