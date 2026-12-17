// Sürüm derlemesinde Windows konsol penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Infernal Till: cehennemde tezgâh arkasında dükkâncılık.
//! Görüntü PS2 dönemi gibi: düşük çözünürlüklü tuval, 15 bit renk, dither.
//!
//! Adrian Padros, Ablası için canını bile verir.

// Bevy sistemleri parametrelerini tek tek ister; sınır burada anlamsız.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod customer;
mod hud;
mod lang;
mod player;
mod ps2;
mod rules;
mod sound;
mod world;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{CursorGrabMode, CursorOptions, PresentMode, WindowResolution};

use lang::Lang;
use rules::{DayReport, Product, Shop};

#[derive(Resource)]
pub struct ShopRes(pub Shop);

/// Gün bittiyse raporu; Enter'a basılınca temizlenir.
#[derive(Resource, Default)]
pub struct DayOver(pub Option<DayReport>);

/// Konuşma kutusundaki son cümle.
#[derive(Resource, Default)]
pub struct Speech {
    pub who: String,
    pub line: String,
    ttl: f32,
}

impl Speech {
    pub fn say(&mut self, who: &str, line: String, ttl: f32) {
        self.who = who.to_string();
        self.line = line;
        self.ttl = ttl;
    }
}

/// Satıştan sonra nişangâhın altında kısa süre görünen kazanç yazısı.
#[derive(Resource, Default)]
pub struct Popup {
    pub text: String,
    ttl: f32,
}

impl Popup {
    pub fn show(&mut self, text: String) {
        self.text = text;
        self.ttl = 1.6;
    }
}

/// `INFERNAL_SHOT=dosya.png`: kendi kendine oynar, ekran görüntüsü alır, kapanır.
#[derive(Resource)]
pub struct Shot {
    path: Option<String>,
    stage: u8,
}

impl Shot {
    pub fn active(&self) -> bool {
        self.path.is_some()
    }

    /// Çekimde gelecek müşteri: `INFERNAL_SHOT_KIND=0..6` (`CustomerKind::ALL` sırası).
    pub fn forced_kind(&self) -> Option<rules::CustomerKind> {
        self.path.as_ref()?;
        let i = std::env::var("INFERNAL_SHOT_KIND").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
        rules::CustomerKind::ALL.get(i).copied()
    }
}

fn main() {
    let shot_path = std::env::var("INFERNAL_SHOT").ok().filter(|s| !s.is_empty());
    let shot_mode = shot_path.is_some();
    let seed = if shot_mode { 2 } else { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) };

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        name: Some("infernal-till".into()),
                        title: "Infernal Till".into(),
                        resolution: if shot_mode { WindowResolution::new(1600, 1200) } else { WindowResolution::new(1280, 720) },
                        // çekimde sabit boy: döşeyen pencere yöneticileri pencereyi yüzdürür, kadraj 4:3 kalır
                        resizable: !shot_mode,
                        present_mode: if shot_mode || std::env::var("INFERNAL_NOVSYNC").is_ok() {
                            PresentMode::AutoNoVsync
                        } else {
                            PresentMode::AutoVsync
                        },
                        ..default()
                    }),
                    primary_cursor_options: Some(CursorOptions {
                        visible: shot_mode,
                        grab_mode: if shot_mode { CursorGrabMode::None } else { CursorGrabMode::Locked },
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin { file_path: resolve_assets_path(), ..default() }),
        )
        .add_plugins(ps2::Ps2Plugin)
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Lang::from_env())
        .insert_resource(ShopRes(shot_shop(seed)))
        .insert_resource(Shot { path: shot_path, stage: 0 })
        .init_resource::<DayOver>()
        .init_resource::<Speech>()
        .init_resource::<Popup>()
        .init_resource::<player::Look>()
        .init_resource::<player::Aim>()
        .init_resource::<player::Holding>()
        .add_systems(Startup, (world::spawn_world, customer::setup, hud::setup, sound::setup).chain())
        .add_systems(
            Update,
            (
                player::grab_cursor,
                player::walk,
                player::look,
                player::aim,
                autopilot,
                player::interact,
                customer::flow,
                clock,
                fade_texts,
                hud::update,
                sound::play,
            )
                .chain(),
        )
        .add_systems(Update, (world::animate,
                world::no_view_shadows, customer::find_heads, customer::animate, player::bob_held, shot_capture))
        .run();
}

/// `INFERNAL_SHOT_FIRED=1`: çekimde gün 3 saniyede biter ve üçüncü ihtarla
/// kovulma ekranı görünür.
fn shot_shop(seed: u64) -> Shop {
    let mut shop = Shop::new(seed);
    if std::env::var_os("INFERNAL_SHOT").is_some() && std::env::var_os("INFERNAL_SHOT_FIRED").is_some() {
        shop.strikes = rules::MAX_STRIKES - 1;
        shop.time_left = 3.0;
    }
    shop
}

/// Dükkân saati; gün bitince rapor açılır, Enter yeni günü başlatır.
fn clock(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut shop: ResMut<ShopRes>, mut over: ResMut<DayOver>, mut sfx: ResMut<sound::Sfx>) {
    if over.0.is_some() {
        if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter) {
            if shop.0.fired() {
                // kovuldun: yeni dükkâncı, birinci gün
                let seed = shop.0.roll(usize::MAX) as u64;
                shop.0 = rules::Shop::new(seed);
            } else {
                shop.0.start_next_day();
            }
            over.0 = None;
        }
        return;
    }
    let before = shop.0.time_left.ceil();
    if let Some(report) = shop.0.tick(time.delta_secs()) {
        over.0 = Some(report);
        sfx.play(sound::Cue::DayEnd, 0.9, 1.0);
    } else if shop.0.time_left.ceil() < before && before <= 10.0 {
        // son on saniye tıkırdar
        sfx.play(sound::Cue::Tick, 0.5, 1.0);
    }
}

fn fade_texts(time: Res<Time>, mut speech: ResMut<Speech>, mut popup: ResMut<Popup>) {
    let dt = time.delta_secs();
    if !speech.line.is_empty() {
        speech.ttl -= dt;
        if speech.ttl <= 0.0 {
            speech.line.clear();
            speech.who.clear();
        }
    }
    if !popup.text.is_empty() {
        popup.ttl -= dt;
        if popup.ttl <= 0.0 {
            popup.text.clear();
        }
    }
}

/// Çekim modunda: ilk müşteri hemen gelir, dükkâncı ruh kavanozunu alır.
fn autopilot(
    mut commands: Commands,
    time: Res<Time>,
    shot: Res<Shot>,
    mut queue: ResMut<customer::Queue>,
    kit: Res<world::Kit>,
    mut holding: ResMut<player::Holding>,
    camera: Query<Entity, With<world::MainCamera>>,
    mut look: ResMut<player::Look>,
) {
    if !shot.active() {
        return;
    }
    if time.elapsed_secs() < 0.5 {
        queue.wait = queue.wait.min(0.2);
    }
    // `INFERNAL_SHOT_YAW=3.14` arkaya (duvar rafına) bakar
    look.yaw = std::env::var("INFERNAL_SHOT_YAW").ok().and_then(|v| v.parse().ok()).unwrap_or(0.0);
    look.pitch = if look.yaw.abs() > 1.0 { -0.3 } else { -0.1 };
    if holding.product.is_none()
        && time.elapsed_secs() > 1.0
        && let Ok(cam) = camera.single()
    {
        player::take(&mut commands, &kit, &mut holding, Product::SoulJar, cam);
    }
}

fn shot_capture(mut commands: Commands, time: Res<Time>, mut shot: ResMut<Shot>) {
    let Some(path) = shot.path.clone() else {
        return;
    };
    let t = time.elapsed_secs();
    if shot.stage == 0 && t > 7.0 {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
        shot.stage = 1;
    } else if shot.stage == 1 && t > 8.5 {
        commands.write_message(AppExit::Success);
        shot.stage = 2;
    }
}

fn resolve_assets_path() -> String {
    let exe_assets = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|dir| dir.join("assets")));
    let candidates = [Some(Path::new("assets").to_path_buf()), exe_assets, Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets"))];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(path) = candidate.canonicalize()
            && path.is_dir()
        {
            return path.to_string_lossy().into_owned();
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").to_string_lossy().into_owned()
}
