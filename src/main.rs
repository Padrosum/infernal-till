// Sürüm derlemesinde Windows konsol penceresi açılmasın.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Infernal Till: cehennemde tezgâh arkasında dükkâncılık.
//! Görüntü PS2 dönemi gibi: düşük çözünürlüklü tuval, 15 bit renk, dither.
//!
//! Adrian Padros, Ablası için canını bile verir.

// Bevy sistemleri parametrelerini tek tek ister; sınır burada anlamsız.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

#[cfg(test)]
mod balance;
mod atmos;
mod customer;
mod hud;
mod lang;
mod menu;
mod orb;
mod player;
mod ps2;
mod rules;
mod save;
mod sound;
mod story;
mod thief;
mod world;

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{CursorGrabMode, CursorOptions, PresentMode, WindowResolution};

use lang::Lang;
use rules::{DayReport, Product, Shop};

#[derive(Resource)]
pub struct ShopRes(pub Shop);

/// Gün bittiyse raporu; Enter'a basılınca temizlenir.
#[derive(Resource, Default)]
pub struct DayOver(pub Option<DayReport>);

/// Gün sonu raporundan sonra gece toptancısı açık mı.
#[derive(Resource, Default)]
pub struct Wholesale(pub bool);

/// Konuşma kutusundaki son cümle.
#[derive(Resource, Default)]
pub struct Speech {
    pub who: String,
    pub line: String,
    ttl: f32,
    /// Cümle söyleneli geçen süre (çene hareketi için).
    pub age: f32,
}

impl Speech {
    pub fn say(&mut self, who: &str, line: String, ttl: f32) {
        self.who = who.to_string();
        self.line = line;
        self.ttl = ttl;
        self.age = 0.0;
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
        let i = std::env::var("INFERNAL_SHOT_KIND")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(0);
        rules::CustomerKind::ALL.get(i).copied()
    }
}

/// Arayüz görselleri PS2 keskinliğinde (en yakın komşu) yüklenir.
pub fn image_nearest(assets: &AssetServer, path: &str) -> Handle<Image> {
    use bevy::image::{ImageLoaderSettings, ImageSampler};
    assets
        .load_builder()
        .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
        .load(path.to_string())
}

/// `INFERNAL_SHOT_SCREEN=title|menu|prologue|story|epilogue`: çekimde açılış ekranları;
/// story gün başı konuşmasını gösterir (`INFERNAL_SHOT_DAY` ile gün seçilir).
fn shot_screen(shot_mode: bool) -> (menu::Screen, bool) {
    if !shot_mode {
        return (menu::Screen::Title, true);
    }
    match std::env::var("INFERNAL_SHOT_SCREEN").ok().as_deref() {
        Some("title") => (menu::Screen::Title, false),
        Some("menu") => (menu::Screen::Menu, false),
        Some("prologue") => (
            menu::Screen::Prologue(
                std::env::var("INFERNAL_SHOT_CARD")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(3),
            ),
            false,
        ),
        Some("story") => (menu::Screen::Playing, true),
        Some("epilogue") => (
            menu::Screen::Epilogue(
                std::env::var("INFERNAL_SHOT_CARD")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0),
            ),
            false,
        ),
        _ => (menu::Screen::Playing, false),
    }
}

fn main() {
    let shot_path = std::env::var("INFERNAL_SHOT")
        .ok()
        .filter(|s| !s.is_empty());
    let shot_mode = shot_path.is_some();
    let (screen, story_on) = shot_screen(shot_mode);
    let seed = if shot_mode {
        2
    } else {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(7)
    };

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        name: Some("infernal-till".into()),
                        title: "Infernal Till".into(),
                        resolution: if shot_mode {
                            WindowResolution::new(1600, 1200)
                        } else {
                            WindowResolution::new(1280, 720)
                        },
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
                        // imleç menüde serbest; dükkâna girince kilitlenir
                        visible: true,
                        grab_mode: CursorGrabMode::None,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: resolve_assets_path(),
                    ..default()
                }),
        )
        .add_plugins(ps2::Ps2Plugin)
        .insert_resource(ClearColor(Color::BLACK))
        .insert_resource(Lang::from_env())
        .insert_resource(ShopRes(shot_shop(seed)))
        .insert_resource(Shot {
            path: shot_path,
            stage: 0,
        })
        .insert_resource(screen)
        .insert_resource(menu::Started(shot_mode))
        .insert_resource(save::SaveFile::new(shot_mode))
        .insert_resource(story::Story::new(story_on))
        .add_message::<menu::NewGame>()
        .add_message::<menu::LoadGame>()
        .add_message::<menu::Finish>()
        .init_resource::<DayOver>()
        .init_resource::<Wholesale>()
        .init_resource::<thief::Plan>()
        .init_resource::<Speech>()
        .init_resource::<Popup>()
        .init_resource::<player::Look>()
        .init_resource::<player::Aim>()
        .init_resource::<player::Holding>()
        .add_systems(
            Startup,
            (
                world::spawn_world,
                atmos::setup,
                customer::setup,
                hud::setup,
                menu::setup,
                sound::setup,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    player::grab_cursor,
                    player::walk,
                    player::look,
                    player::aim,
                    autopilot,
                    player::interact,
                    orb::decide,
                    thief::shoo,
                    customer::flow,
                    thief::run,
                    story::tell,
                    clock,
                    player::report_cursor,
                    fade_texts,
                )
                    .chain()
                    .run_if(menu::playing),
                (
                    menu::input,
                    menu::new_game,
                    menu::load_game,
                    menu::finish,
                    menu::show,
                    hud::update,
                    hud::wholesale_view,
                    hud::hints,
                    hud::captions,
                    hud::scale,
                    sound::play,
                    sound::mix,
                )
                    .chain(),
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                world::animate,
                atmos::weather,
                atmos::motes,
                world::no_view_shadows,
                world::show_stock,
                orb::animate,
                customer::find_joints,
                customer::animate,
                player::bob_held,
                shot_capture,
                stage_scene,
            ),
        )
        .run();
}

/// `INFERNAL_SHOT_FIRED=1`: çekimde gün 3 saniyede biter ve üçüncü ihtarla
/// kovulma ekranı görünür.
fn shot_shop(seed: u64) -> Shop {
    let mut shop = Shop::new(seed);
    if std::env::var_os("INFERNAL_SHOT").is_some()
        && std::env::var_os("INFERNAL_SHOT_FIRED").is_some()
    {
        shop.strikes = rules::MAX_STRIKES - 1;
        shop.time_left = 3.0;
    }
    // `INFERNAL_SHOT_MOON=1`: Kızıl Ay günü
    if std::env::var_os("INFERNAL_SHOT").is_some() && std::env::var_os("INFERNAL_SHOT_MOON").is_some() {
        shop.blood_moon = true;
    }
    if let Some(day) = std::env::var("INFERNAL_SHOT_DAY")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        shop.day = day;
    }
    shop
}

/// Dükkân saati; gün bitince rapor açılır, Enter yeni günü başlatır.
#[allow(clippy::too_many_arguments)]
fn clock(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut shop: ResMut<ShopRes>,
    mut over: ResMut<DayOver>,
    mut wholesale: ResMut<Wholesale>,
    mut sfx: ResMut<sound::Sfx>,
    story: Res<story::Story>,
    mouse: Res<ButtonInput<MouseButton>>,
    cards: Query<(&hud::Card, &bevy::ui::RelativeCursorPosition)>,
    up_cards: Query<(&hud::UpgradeCard, &bevy::ui::RelativeCursorPosition)>,
    mut save: ResMut<save::SaveFile>,
) {
    if over.0.is_some() {
        let enter = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
        if wholesale.0 {
            // gece toptancısı: 1-6 bir tane, Shift ile beşli
            const DIGITS: [KeyCode; 6] = [
                KeyCode::Digit1,
                KeyCode::Digit2,
                KeyCode::Digit3,
                KeyCode::Digit4,
                KeyCode::Digit5,
                KeyCode::Digit6,
            ];
            let many = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            // fare: karta tık bir tane, Shift ile beşli
            let clicked = mouse
                .just_pressed(MouseButton::Left)
                .then(|| cards.iter().find(|(_, r)| r.cursor_over()).map(|(c, _)| c.0))
                .flatten();
            for (i, key) in DIGITS.into_iter().enumerate() {
                if keys.just_pressed(key) || clicked == Some(i) {
                    let ok = shop.0.buy(Product::ALL[i], if many { 5 } else { 1 });
                    sfx.play(
                        if ok {
                            sound::Cue::Sale
                        } else {
                            sound::Cue::Wrong
                        },
                        0.6,
                        if ok { 1.2 } else { 1.0 },
                    );
                }
            }
            // yükseltmeler: 7 8 9 0 ya da karta tık
            const UP_KEYS: [KeyCode; 4] = [KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9, KeyCode::Digit0];
            let up_clicked = mouse
                .just_pressed(MouseButton::Left)
                .then(|| up_cards.iter().find(|(_, r)| r.cursor_over()).map(|(c, _)| c.0))
                .flatten();
            for (i, key) in UP_KEYS.into_iter().enumerate() {
                if keys.just_pressed(key) || up_clicked == Some(i) {
                    let ok = shop.0.buy_upgrade(rules::Upgrade::ALL[i]);
                    sfx.play(if ok { sound::Cue::DayEnd } else { sound::Cue::Wrong }, 0.6, if ok { 1.6 } else { 1.0 });
                }
            }
            if enter {
                shop.0.start_next_day();
                wholesale.0 = false;
                over.0 = None;
                save.write(&shop.0, rules::SavePhase::Morning);
            }
        } else if enter {
            if shop.0.fired() {
                // kovuldun: yeni dükkâncı, birinci gün
                let seed = shop.0.roll(usize::MAX) as u64;
                shop.0 = rules::Shop::new(seed);
                over.0 = None;
                save.write(&shop.0, rules::SavePhase::Morning);
            } else {
                wholesale.0 = true;
            }
        }
        return;
    }
    if story.telling() {
        // gün başı konuşması sürerken dükkân kapısı kapalı, saat durur
        return;
    }
    let before = shop.0.time_left.ceil();
    if let Some(report) = shop.0.tick(time.delta_secs()) {
        over.0 = Some(report);
        // kovulan dükkâncının kaydı kalmaz; yoksa gece kaydı (toptancıdan önce)
        if report.fired() {
            save.delete();
        } else {
            save.write(&shop.0, rules::SavePhase::Night);
        }
        sfx.play(sound::Cue::DayEnd, 0.9, 1.0);
    } else if shop.0.time_left.ceil() < before && before <= 10.0 {
        // son on saniye tıkırdar
        sfx.play(sound::Cue::Tick, 0.5, 1.0);
    }
}

fn fade_texts(time: Res<Time>, mut speech: ResMut<Speech>, mut popup: ResMut<Popup>) {
    let dt = time.delta_secs();
    if !speech.line.is_empty() {
        speech.age += dt;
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
    look.yaw = std::env::var("INFERNAL_SHOT_YAW")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0);
    look.pitch = if look.yaw.abs() > 1.0 { -0.3 } else { -0.1 };
    if holding.product.is_none()
        && shot_scene().as_deref() != Some("orb")
        && time.elapsed_secs() > 1.0
        && let Ok(cam) = camera.single()
    {
        player::take(&mut commands, &kit, &mut holding, Product::SoulJar, cam);
    }
}

/// `INFERNAL_SHOT_SCENE`: orb (sahte küre muayenede), thief (hırsız imp),
/// wholesale (gece toptancısı).
fn shot_scene() -> Option<String> {
    std::env::var("INFERNAL_SHOT_SCENE").ok()
}

fn stage_scene(
    mut commands: Commands,
    time: Res<Time>,
    shot: Res<Shot>,
    kit: Res<world::Kit>,
    camera: Query<Entity, With<world::MainCamera>>,
    mut shop: ResMut<ShopRes>,
    mut over: ResMut<DayOver>,
    mut wholesale: ResMut<Wholesale>,
    mut plan: ResMut<thief::Plan>,
    mut customers: Query<&mut customer::Customer>,
    mut speech: ResMut<Speech>,
    lang: Res<Lang>,
    mut done: Local<bool>,
) {
    if !shot.active() || *done {
        return;
    }
    let t = time.elapsed_secs();
    // `INFERNAL_SHOT_GESTURE=point|offer|happy|angry|storm`: çekimden biraz önce
    // tezgâhtaki müşteri bu hareketi yapar (`INFERNAL_SHOT_GESTURE_AT`, varsayılan 0.6 sn önce)
    if let Ok(name) = std::env::var("INFERNAL_SHOT_GESTURE") {
        let lead: f32 = std::env::var("INFERNAL_SHOT_GESTURE_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(0.6);
        if t > 7.0 - lead
            && let Some(mut c) = customers.iter_mut().find(|c| c.step == customer::Step::Waiting)
        {
            use customer::Gesture as G;
            c.act(match name.as_str() {
                "point" => G::Point,
                "offer" => G::Offer,
                "angry" => G::Angry,
                "storm" => G::StormOff,
                _ => G::Happy,
            });
            *done = true;
        }
        return;
    }
    match shot_scene().as_deref() {
        Some("wholesale") if t > 2.0 => {
            shop.0.wallet = 180;
            shop.0.stock[2] = 1;
            over.0 = Some(shop.0.report());
            wholesale.0 = true;
            *done = true;
        }
        Some("thief") if t > 2.5 => {
            plan.day = shop.0.day;
            plan.at = Some(shop.0.time_left + 1.0);
            *done = true;
        }
        Some("orb") if t > 5.0 => {
            if let Some(mut c) = customers
                .iter_mut()
                .find(|c| c.step == customer::Step::Waiting)
                && let Ok(cam) = camera.single()
            {
                let sale = rules::Sale { price: 50, tip: 0 };
                orb::place(
                    &mut commands,
                    &kit,
                    &mut c,
                    sale,
                    Some(rules::Flaw::Stamp),
                    Some(cam),
                );
                speech.say(
                    lang.customer(c.order.kind),
                    lang.pays_with_orb(1).to_string(),
                    99.0,
                );
                *done = true;
            }
        }
        _ => {}
    }
}

fn shot_capture(mut commands: Commands, time: Res<Time>, mut shot: ResMut<Shot>) {
    let Some(path) = shot.path.clone() else {
        return;
    };
    let t = time.elapsed_secs();
    // `INFERNAL_SHOT_TIME=12`: çekim anı (varsayılan 7 sn)
    let at: f32 = std::env::var("INFERNAL_SHOT_TIME").ok().and_then(|v| v.parse().ok()).unwrap_or(7.0);
    if shot.stage == 0 && t > at {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        shot.stage = 1;
    } else if shot.stage == 1 && t > at + 1.5 {
        commands.write_message(AppExit::Success);
        shot.stage = 2;
    }
}

fn resolve_assets_path() -> String {
    let exe_assets = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("assets")));
    let candidates = [
        Some(Path::new("assets").to_path_buf()),
        exe_assets,
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if let Ok(path) = candidate.canonicalize()
            && path.is_dir()
        {
            return path.to_string_lossy().into_owned();
        }
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .to_string_lossy()
        .into_owned()
}
