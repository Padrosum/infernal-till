//! Giriş ekranı, ana menü, önsöz ve duraklatma (DESIGN.md "Menüler").
//!
//! Akış: Başlık (bir tuşa bas) → Menü → Yeni oyunda önsöz kartları → Dükkân.
//! Dükkânda Esc menüyü açar ve oyunu durdurur; oyun sistemleri yalnız
//! `Screen::Playing` iken çalışır. Menü dükkânın üstüne kararmış perde olarak
//! açılır: arkada sahne yaşamaya devam eder, oyuncu nerede olduğunu unutmaz.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::hud::{BLOOD, BONE, INK, bg, column, font, row};
use crate::image_nearest;
use crate::lang::Lang;
use crate::sound::{Cue, Sfx};
use crate::story::{EPILOGUE, PROLOGUE, Story};

#[derive(Resource, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Menu,
    Prologue(usize),
    Playing,
    /// Yabancıyla gidince bitiş kartları; sonunda oyun sıfırlanır.
    Epilogue(usize),
}

/// Bir oyun başlatıldı mı (menüde "Devam" görünür).
#[derive(Resource, Default)]
pub struct Started(pub bool);

pub fn playing(screen: Res<Screen>) -> bool {
    *screen == Screen::Playing
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Continue,
    NewGame,
    Language,
    Quit,
}

const ITEMS: [Item; 4] = [Item::Continue, Item::NewGame, Item::Language, Item::Quit];

#[derive(Component)]
pub struct TitleBox;
#[derive(Component)]
pub struct MenuBox;
#[derive(Component)]
pub struct PrologueBox;
#[derive(Component)]
pub struct Curtain;
#[derive(Component)]
pub struct ItemLabel(Item);
#[derive(Component)]
pub enum Copy {
    Tagline,
    PressKey,
    Prologue,
    PrologueHint,
    MenuHint,
}

#[derive(Resource, Default)]
pub struct Focus(usize);

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let display: Handle<Font> = assets.load("fonts/NotoSerifDisplay-Black.ttf");
    let bold: Handle<Font> = assets.load("fonts/NotoSans-Bold.ttf");
    let regular: Handle<Font> = assets.load("fonts/NotoSans-Regular.ttf");
    let logo = image_nearest(&assets, "ui/logo.png");
    let parchment = image_nearest(&assets, "ui/parchment.png");
    let plank = image_nearest(&assets, "ui/plank.png");

    let full = || Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    };

    commands.spawn((
        full(),
        BackgroundColor(Color::srgba(0.02, 0.008, 0.0, 0.72)),
        GlobalZIndex(20),
        Curtain,
        children![
            // giriş: logo, tek cümlelik özet, bir tuşa bas
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(18.0),
                    ..full()
                },
                TitleBox,
                children![
                    (
                        Node {
                            width: Val::Px(700.0),
                            height: Val::Px(200.0),
                            ..default()
                        },
                        ImageNode::new(logo.clone())
                    ),
                    (
                        Text::new(""),
                        font(&regular, 22.0),
                        TextColor(BONE),
                        Copy::Tagline
                    ),
                    (
                        Node {
                            margin: UiRect::top(Val::Px(48.0)),
                            ..default()
                        },
                        children![(
                            Text::new(""),
                            font(&bold, 18.0),
                            TextColor(BONE.with_alpha(0.75)),
                            Copy::PressKey
                        )]
                    ),
                ],
            ),
            // ana menü: solda logo ve parşömen üstünde seçenekler
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::left(Val::Percent(8.0)),
                    row_gap: Val::Px(20.0),
                    ..full()
                },
                MenuBox,
                Visibility::Hidden,
                children![
                    (
                        Node {
                            width: Val::Px(420.0),
                            height: Val::Px(120.0),
                            ..default()
                        },
                        ImageNode::new(logo)
                    ),
                    (
                        Node {
                            width: Val::Px(360.0),
                            padding: UiRect::axes(Val::Px(30.0), Val::Px(30.0)),
                            ..column(6.0)
                        },
                        children![
                            bg(&parchment, 24.0),
                            item(Item::Continue, &display, &plank),
                            item(Item::NewGame, &display, &plank),
                            item(Item::Language, &display, &plank),
                            item(Item::Quit, &display, &plank),
                        ],
                    ),
                    (
                        Text::new(""),
                        font(&regular, 16.0),
                        TextColor(BONE.with_alpha(0.75)),
                        Copy::MenuHint
                    ),
                ],
            ),
            // önsöz: siyah sayfa, tek cümle
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..full()
                },
                BackgroundColor(Color::srgb(0.01, 0.004, 0.0)),
                PrologueBox,
                Visibility::Hidden,
                children![
                    (
                        Node {
                            max_width: Val::Px(860.0),
                            padding: UiRect::horizontal(Val::Px(40.0)),
                            ..default()
                        },
                        children![(
                            Text::new(""),
                            font(&display, 34.0),
                            TextColor(BONE),
                            TextLayout::justify(Justify::Center),
                            Copy::Prologue
                        )],
                    ),
                    (
                        Node {
                            position_type: PositionType::Absolute,
                            bottom: Val::Px(36.0),
                            ..default()
                        },
                        children![(
                            Text::new(""),
                            font(&regular, 16.0),
                            TextColor(BONE.with_alpha(0.6)),
                            Copy::PrologueHint
                        )],
                    ),
                ],
            ),
        ],
    ));
    commands.init_resource::<Focus>();
}

/// Menü seçeneği: odaktayken kömür levha üstünde kemik, değilken parşömende mürekkep.
fn item(item: Item, face: &Handle<Font>, plank: &Handle<Image>) -> impl Bundle {
    (
        RelativeCursorPosition::default(),
        Node {
            padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
            ..row(0.0)
        },
        item,
        children![
            (bg(plank, 14.0), Visibility::Hidden, ItemPlank),
            (
                Text::new(""),
                font(face, 28.0),
                TextColor(INK),
                ItemLabel(item)
            ),
        ],
    )
}

#[derive(Component)]
pub struct ItemPlank;

fn label(item: Item, lang: Lang) -> &'static str {
    match (item, lang) {
        (Item::Continue, Lang::Tr) => "Devam et",
        (Item::Continue, Lang::En) => "Continue",
        (Item::NewGame, Lang::Tr) => "Yeni oyun",
        (Item::NewGame, Lang::En) => "New game",
        (Item::Language, Lang::Tr) => "Dil: Türkçe",
        (Item::Language, Lang::En) => "Language: English",
        (Item::Quit, Lang::Tr) => "Çık",
        (Item::Quit, Lang::En) => "Quit",
    }
}

fn copy(c: &Copy, lang: Lang) -> &'static str {
    match (c, lang) {
        (Copy::Tagline, Lang::Tr) => {
            "Öldün, cehenneme düştün. Cezan: tezgâhın arkasında satış yapmak."
        }
        (Copy::Tagline, Lang::En) => {
            "You died and fell into hell. Your sentence: working the till."
        }
        (Copy::PressKey, Lang::Tr) => "Bir tuşa bas",
        (Copy::PressKey, Lang::En) => "Press any key",
        (Copy::PrologueHint, Lang::Tr) => "[Boşluk] Devam    [Esc] Geç",
        (Copy::PrologueHint, Lang::En) => "[Space] Next    [Esc] Skip",
        (Copy::MenuHint, Lang::Tr) => "[W/S] Seç    [Enter] Onayla    [Esc] Geri",
        (Copy::MenuHint, Lang::En) => "[W/S] Select    [Enter] Confirm    [Esc] Back",
        (Copy::Prologue, _) => "",
    }
}

/// "Devam et" oyun sürerken ya da diskte kayıt varken görünür.
fn visible_items(can_continue: bool) -> Vec<Item> {
    ITEMS
        .into_iter()
        .filter(|i| *i != Item::Continue || can_continue)
        .collect()
}

fn set_cursor(cursor: &mut CursorOptions, locked: bool) {
    cursor.grab_mode = if locked {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    cursor.visible = !locked;
}

/// Klavye ve fare girdisi; ekranlar arası geçişler.
#[allow(clippy::too_many_arguments)]
pub fn input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut screen: ResMut<Screen>,
    mut started: ResMut<Started>,
    mut focus: ResMut<Focus>,
    mut lang: ResMut<Lang>,
    mut sfx: ResMut<Sfx>,
    buttons: Query<(&RelativeCursorPosition, &Item)>,
    mut hovered: Local<Option<Item>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    shot: Res<crate::Shot>,
    (mut reset, mut load, mut finish): (MessageWriter<NewGame>, MessageWriter<LoadGame>, MessageWriter<Finish>),
    day_over: Res<crate::DayOver>,
    save: Res<crate::save::SaveFile>,
) {
    if shot.active() {
        return;
    }
    let next = keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::NumpadEnter)
        || keys.just_pressed(KeyCode::Space);
    let esc = keys.just_pressed(KeyCode::Escape);
    match *screen {
        Screen::Title => {
            if keys.get_just_pressed().next().is_some() || mouse.just_pressed(MouseButton::Left) {
                *screen = Screen::Menu;
                focus.0 = 0;
                sfx.play(Cue::PutBack, 0.6, 0.8);
            }
        }
        Screen::Prologue(i) => {
            if esc || ((next || mouse.just_pressed(MouseButton::Left)) && i + 1 >= PROLOGUE.len()) {
                *screen = Screen::Playing;
                set_cursor(&mut cursor, day_over.0.is_none());
            } else if next || mouse.just_pressed(MouseButton::Left) {
                *screen = Screen::Prologue(i + 1);
                sfx.play(Cue::Tick, 0.4, 0.7);
            }
        }
        Screen::Epilogue(i) => {
            if next || mouse.just_pressed(MouseButton::Left) {
                if i + 1 >= EPILOGUE.len() {
                    // oyun bitti: kayıt silinir, başlığa dönülür
                    finish.write(Finish);
                    started.0 = false;
                    *screen = Screen::Title;
                } else {
                    *screen = Screen::Epilogue(i + 1);
                    sfx.play(Cue::Tick, 0.4, 0.7);
                }
            }
        }
        Screen::Playing => {
            if esc {
                *screen = Screen::Menu;
                focus.0 = 0;
                set_cursor(&mut cursor, false);
            }
        }
        Screen::Menu => {
            let items = visible_items(started.0 || save.exists);
            let up = keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp);
            let down = keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown);
            if up || down {
                let n = items.len();
                focus.0 = if up {
                    (focus.0 + n - 1) % n
                } else {
                    (focus.0 + 1) % n
                };
                sfx.play(Cue::Tick, 0.4, 1.0);
            }
            let mut chosen = (keys.just_pressed(KeyCode::Enter)
                || keys.just_pressed(KeyCode::NumpadEnter)
                || keys.just_pressed(KeyCode::Space))
            .then(|| items.get(focus.0).copied())
            .flatten();
            // fare: üstüne gelinen seçenek odak alır (yalnız değişince, klavyeyi ezmesin), tık onaylar
            let over = buttons
                .iter()
                .find(|(r, item)| r.cursor_over() && items.contains(item))
                .map(|(_, i)| *i);
            if over != *hovered {
                *hovered = over;
                if let Some(i) = over.and_then(|o| items.iter().position(|x| *x == o)) {
                    focus.0 = i;
                }
            }
            if mouse.just_pressed(MouseButton::Left) && over.is_some() {
                chosen = over;
            }
            if esc && started.0 {
                *screen = Screen::Playing;
                set_cursor(&mut cursor, day_over.0.is_none());
                return;
            }
            match chosen {
                Some(Item::Continue) => {
                    if !started.0 {
                        // açılışta: kayıttan yükle
                        load.write(LoadGame);
                        started.0 = true;
                        sfx.play(Cue::DayEnd, 0.5, 0.7);
                    }
                    *screen = Screen::Playing;
                    set_cursor(&mut cursor, day_over.0.is_none());
                }
                Some(Item::NewGame) => {
                    // eski kayıt silinir, birinci gün kaydedilir
                    reset.write(NewGame);
                    started.0 = true;
                    *screen = Screen::Prologue(0);
                    sfx.play(Cue::DayEnd, 0.5, 0.7);
                }
                Some(Item::Language) => {
                    *lang = match *lang {
                        Lang::Tr => Lang::En,
                        Lang::En => Lang::Tr,
                    };
                    sfx.play(Cue::PutBack, 0.6, 1.1);
                }
                Some(Item::Quit) => {
                    commands.write_message(AppExit::Success);
                }
                None => {}
            }
        }
    }
}

/// Yeni oyun: dükkân, hikâye ve sahnedeki müşteriler sıfırlanır.
#[derive(Message)]
pub struct NewGame;

#[allow(clippy::too_many_arguments)]
pub fn new_game(
    mut commands: Commands,
    mut events: MessageReader<NewGame>,
    mut shop: ResMut<crate::ShopRes>,
    mut over: ResMut<crate::DayOver>,
    mut wholesale: ResMut<crate::Wholesale>,
    mut story: ResMut<Story>,
    mut speech: ResMut<crate::Speech>,
    mut queue: ResMut<crate::customer::Queue>,
    mut holding: ResMut<crate::player::Holding>,
    mut save: ResMut<crate::save::SaveFile>,
    actors: Query<
        Entity,
        Or<(
            With<crate::customer::Customer>,
            With<crate::orb::Orb>,
            With<crate::thief::Thief>,
        )>,
    >,
) {
    if events.read().count() == 0 {
        return;
    }
    let seed = shop.0.roll(usize::MAX) as u64;
    shop.0 = crate::rules::Shop::new(seed);
    over.0 = None;
    wholesale.0 = false;
    story.reset();
    speech.line.clear();
    speech.who.clear();
    queue.wait = 1.5;
    crate::player::drop_held(&mut commands, &mut holding);
    for e in &actors {
        commands.entity(e).despawn();
    }
    save.delete();
    save.write(&shop.0, crate::rules::SavePhase::Morning);
}

/// Oyun "Bahçe" sonuyla bitti: dükkân sıfırlanır, kayıt silinir.
#[derive(Message)]
pub struct Finish;

pub fn finish(
    mut events: MessageReader<Finish>,
    mut reset: MessageWriter<NewGame>,
    mut save: ResMut<crate::save::SaveFile>,
    mut done: Local<bool>,
) {
    if *done {
        // yeni oyunun yazdığı birinci gün kaydı da silinir: menüde "Devam" olmasın
        save.delete();
        *done = false;
    }
    if events.read().count() > 0 {
        reset.write(NewGame);
        *done = true;
    }
}

/// Açılışta "Devam et": dükkân kayıttan gelir. Gece kaydıysa toptancı açılır.
#[derive(Message)]
pub struct LoadGame;

pub fn load_game(
    mut events: MessageReader<LoadGame>,
    save: Res<crate::save::SaveFile>,
    mut shop: ResMut<crate::ShopRes>,
    mut over: ResMut<crate::DayOver>,
    mut wholesale: ResMut<crate::Wholesale>,
    mut story: ResMut<Story>,
    mut queue: ResMut<crate::customer::Queue>,
) {
    if events.read().count() == 0 {
        return;
    }
    let Some((loaded, phase)) = save.load() else {
        warn!("kayıt okunamadı; yeni dükkân açılıyor");
        return;
    };
    shop.0 = loaded;
    story.reset();
    queue.wait = 1.5;
    if phase == crate::rules::SavePhase::Night {
        // bugünün konuşması yapıldı; Enter ile ertesi sabah
        story.told = shop.0.day;
        over.0 = Some(shop.0.report());
        wholesale.0 = true;
    } else {
        over.0 = None;
        wholesale.0 = false;
    }
}

/// Ekrana göre görünürlük ve metinler.
#[allow(clippy::type_complexity)]
pub fn show(
    screen: Res<Screen>,
    started: Res<Started>,
    save: Res<crate::save::SaveFile>,
    focus: Res<Focus>,
    lang: Res<Lang>,
    mut boxes: ParamSet<(
        Single<&mut Visibility, With<Curtain>>,
        Single<&mut Visibility, With<TitleBox>>,
        Single<&mut Visibility, With<MenuBox>>,
        Single<&mut Visibility, With<PrologueBox>>,
    )>,
    mut items: Query<(&Item, &mut Node, &Children)>,
    mut planks: Query<
        &mut Visibility,
        (
            With<ItemPlank>,
            Without<Curtain>,
            Without<TitleBox>,
            Without<MenuBox>,
            Without<PrologueBox>,
        ),
    >,
    mut labels: Query<(&ItemLabel, &mut Text, &mut TextColor), Without<Copy>>,
    mut copies: Query<(&Copy, &mut Text, &mut TextColor), Without<ItemLabel>>,
) {
    let lang = *lang;
    let s = *screen;
    let vis = |on: bool| {
        if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    };
    let set = |v: &mut Visibility, want: Visibility| {
        if *v != want {
            *v = want;
        }
    };
    set(&mut boxes.p0(), vis(s != Screen::Playing));
    set(&mut boxes.p1(), vis(s == Screen::Title));
    set(&mut boxes.p2(), vis(s == Screen::Menu));
    set(&mut boxes.p3(), vis(matches!(s, Screen::Prologue(_) | Screen::Epilogue(_))));

    let shown = visible_items(started.0 || save.exists);
    let focused = shown.get(focus.0.min(shown.len() - 1)).copied();
    for (item, mut node, children) in &mut items {
        let display = if shown.contains(item) {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != display {
            node.display = display;
        }
        for c in children {
            if let Ok(mut v) = planks.get_mut(*c) {
                set(&mut v, vis(focused == Some(*item)));
            }
        }
    }
    for (l, mut text, mut color) in &mut labels {
        let want = label(l.0, lang);
        if text.0 != want {
            text.0 = want.to_string();
        }
        // odak kömür levhada kemik, diğerleri parşömende mürekkep
        color.0 = if focused == Some(l.0) { BONE } else { INK };
    }
    for (c, mut text, mut color) in &mut copies {
        let want = match (c, s) {
            (Copy::Prologue, Screen::Prologue(i)) => {
                let (tr, en) = PROLOGUE[i.min(PROLOGUE.len() - 1)];
                // son kart damga: kan rengi
                color.0 = if i + 1 == PROLOGUE.len() { BLOOD } else { BONE };
                if lang == Lang::Tr { tr } else { en }
            }
            (Copy::Prologue, Screen::Epilogue(i)) => {
                let (tr, en) = EPILOGUE[i.min(EPILOGUE.len() - 1)];
                color.0 = if i + 1 == EPILOGUE.len() { BLOOD } else { BONE };
                if lang == Lang::Tr { tr } else { en }
            }
            (Copy::Prologue, _) => "",
            (Copy::PrologueHint, Screen::Epilogue(_)) => match lang {
                Lang::Tr => "[Boşluk] Devam",
                Lang::En => "[Space] Next",
            },
            _ => copy(c, lang),
        };
        if text.0 != want {
            text.0 = want.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(Screen::Title)
            .insert_resource(Started(false))
            .init_resource::<Focus>()
            .insert_resource(Lang::Tr)
            .insert_resource(Sfx::silent())
            .insert_resource(crate::Shot { path: None, stage: 0 })
            .insert_resource(crate::save::SaveFile::none())
            .add_message::<NewGame>()
            .add_message::<LoadGame>()
            .add_message::<Finish>()
            .init_resource::<crate::DayOver>()
            .add_systems(Update, input);
        app.world_mut().spawn((CursorOptions::default(), PrimaryWindow));
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }

    fn screen(app: &App) -> Screen {
        *app.world().resource::<Screen>()
    }

    fn locked(app: &mut App) -> bool {
        let mut q = app.world_mut().query::<&CursorOptions>();
        q.single(app.world()).unwrap().grab_mode == CursorGrabMode::Locked
    }

    #[test]
    fn title_menu_prologue_play_pause() {
        let mut app = app();
        tap(&mut app, KeyCode::KeyA);
        assert_eq!(screen(&app), Screen::Menu);
        // oyun başlamadan "Devam" yok: ilk seçenek yeni oyun
        tap(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Prologue(0));
        assert!(app.world().resource::<Started>().0);
        for i in 1..PROLOGUE.len() {
            tap(&mut app, KeyCode::Space);
            assert_eq!(screen(&app), Screen::Prologue(i));
        }
        tap(&mut app, KeyCode::Space);
        assert_eq!(screen(&app), Screen::Playing);
        assert!(locked(&mut app));

        // Esc duraklatır, imleç serbest; Esc tekrar devam ettirir
        tap(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Menu);
        assert!(!locked(&mut app));
        tap(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Playing);

        // menüden dil değişir: Devam, Yeni oyun, Dil
        tap(&mut app, KeyCode::Escape);
        tap(&mut app, KeyCode::KeyS);
        tap(&mut app, KeyCode::KeyS);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(*app.world().resource::<Lang>(), Lang::En);

        // başlamış oyunda yeni oyun sıfırlama mesajı gönderir, önsöze döner
        let before = app.world().resource::<Messages<NewGame>>().len();
        tap(&mut app, KeyCode::KeyW);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Prologue(0));
        assert_eq!(app.world().resource::<Messages<NewGame>>().len(), before + 1);

        // önsöz Esc ile geçilir
        tap(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), Screen::Playing);
    }

    /// Diskte gece kaydı varken açılış: "Devam et" ilk seçenek, dükkânı
    /// kayıttan getirir ve gece toptancısını açar.
    #[test]
    fn continue_loads_night_save() {
        use crate::rules::{SavePhase, Shop};
        let dir = std::env::temp_dir().join(format!("infernal-till-menu-{}", std::process::id()));
        let path = dir.join("kayit.txt");
        let mut shop = Shop::new(5);
        shop.day = 6;
        shop.wallet = 77;
        crate::save::SaveFile::at(path.clone()).write(&shop, SavePhase::Night);

        let mut app = app();
        app.insert_resource(crate::save::SaveFile::at(path))
            .insert_resource(crate::ShopRes(Shop::new(1)))
            .init_resource::<crate::Wholesale>()
            .insert_resource(Story::new(true))
            .insert_resource(crate::customer::Queue { wait: 0.0 })
            .add_systems(Update, load_game.after(input));
        tap(&mut app, KeyCode::KeyA);
        tap(&mut app, KeyCode::Enter);
        assert_eq!(screen(&app), Screen::Playing);
        let w = app.world();
        assert_eq!((w.resource::<crate::ShopRes>().0.day, w.resource::<crate::ShopRes>().0.wallet), (6, 77));
        assert!(w.resource::<crate::Wholesale>().0);
        assert!(w.resource::<crate::DayOver>().0.is_some());
        assert_eq!(w.resource::<Story>().told, 6);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
