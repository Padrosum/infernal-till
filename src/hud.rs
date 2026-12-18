//! Ekran arayüzü (DESIGN.md "Kömür defteri"): köşelerde kömür tahta levhalar,
//! altta portreli parşömen konuşma fişi ve sabır fitili, tuş başlıklı ipuçları,
//! gün sonu için defter sayfası. Görseller `assets/ui/` (tools/ui.py üretir).

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use bevy::sprite::{BorderRect, SliceScaleMode, TextureSlicer};
use bevy::ui::widget::NodeImageMode;
use bevy::ui::RelativeCursorPosition;

use crate::customer::{Customer, Step};
use crate::lang::Lang;
use crate::player::{Aim, Holding};
use crate::rules::CustomerKind;
use crate::{DayOver, Popup, ShopRes, Speech};

/// Koyu zemin üstündeki bütün yazı.
pub(crate) const BONE: Color = Color::srgb(0.925, 0.863, 0.737);
/// Parşömen üstündeki yazı.
pub(crate) const INK: Color = Color::srgb(0.165, 0.09, 0.063);
/// Yalnız para: ruh, fiyat, satış.
pub(crate) const EMBER: Color = Color::srgb(0.957, 0.659, 0.227);
/// Yalnız tehdit, kömür zeminde.
pub(crate) const BLOOD: Color = Color::srgb(1.0, 0.353, 0.235);
/// Yalnız tehdit, parşömende.
pub(crate) const BLOOD_INK: Color = Color::srgb(0.51, 0.086, 0.063);
pub(crate) const SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.75);

#[derive(Resource)]
pub struct Ui {
    bold: Handle<Font>,
    regular: Handle<Font>,
    keycap: Handle<Image>,
    items: [Handle<Image>; 6],
    portraits: [Handle<Image>; 7],
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Day,
    Quota,
    Souls,
    Clock,
    Holding,
    Speaker,
    Line,
    AimLabel,
    Popup,
    ReportTitle,
    Report,
}

/// Dile bağlı sabit başlık ("İHTAR", "RUH", "ELİNDE").
#[derive(Component, Clone, Copy)]
pub enum Caption {
    Strikes,
    Souls,
    Holding,
}

#[derive(Component)]
pub struct SpeechBox;
#[derive(Component)]
pub struct ReportBox;
#[derive(Component)]
pub struct HoldingBox;
#[derive(Component)]
pub struct HoldingIcon;
#[derive(Component)]
pub struct Portrait;
#[derive(Component)]
pub struct FuseRow;
#[derive(Component)]
pub struct Fuse;
#[derive(Component)]
pub struct FuseWarn;
#[derive(Component)]
pub struct StrikeSlot(u32);
#[derive(Component)]
pub struct HintRow;
/// Dükkân arayüzünün kök düğümleri; menü ve önsözde gizlenir.
#[derive(Component)]
pub struct HudRoot;

pub(crate) fn font(face: &Handle<Font>, px: f32) -> TextFont {
    TextFont {
        font: face.clone().into(),
        font_size: FontSize::Px(px),
        ..default()
    }
}

pub(crate) fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::splat(2.0),
        color: SHADOW,
    }
}

/// Levha ya da parşömen üstündeki yazı: gölgesiz.
fn text(field: Field, face: &Handle<Font>, px: f32, color: Color) -> impl Bundle {
    (Text::new(""), font(face, px), TextColor(color), field)
}

/// Sahnenin üstünde duran yazı: okunsun diye gölgeli.
fn floating(field: Field, face: &Handle<Font>, px: f32, color: Color) -> impl Bundle {
    (text(field, face, px, color), shadow())
}

fn caption(c: Caption, face: &Handle<Font>, px: f32) -> impl Bundle {
    (
        Text::new(""),
        font(face, px),
        TextColor(BONE.with_alpha(0.72)),
        c,
    )
}

pub(crate) fn sliced(image: &Handle<Image>, border: f32) -> ImageNode {
    ImageNode::new(image.clone()).with_mode(NodeImageMode::Sliced(TextureSlicer {
        border: BorderRect::all(border),
        center_scale_mode: SliceScaleMode::Stretch,
        sides_scale_mode: SliceScaleMode::Stretch,
        max_corner_scale: 2.0,
    }))
}

fn icon(image: &Handle<Image>, px: f32) -> impl Bundle {
    (
        Node {
            width: Val::Px(px),
            height: Val::Px(px),
            flex_shrink: 0.0,
            ..default()
        },
        ImageNode::new(image.clone()),
    )
}

pub(crate) fn row(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        align_items: AlignItems::Center,
        column_gap: Val::Px(gap),
        ..default()
    }
}

pub(crate) fn column(gap: f32) -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(gap),
        ..default()
    }
}

/// Kömür tahta levha: köşedeki sayaçların kutusu; zemini `bg` ile ilk çocuk.
fn plank(mut node: Node) -> Node {
    node.padding = UiRect::axes(Val::Px(18.0), Val::Px(12.0));
    node
}

/// 9 dilimli zemin, kutunun ilk çocuğu olarak arkada. Görsel kutunun kendisine
/// konsa Bevy kutuyu resmin boyunda ölçer, dolgu ve içerik yok sayılır.
pub(crate) fn bg(image: &Handle<Image>, border: f32) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            top: Val::Px(0.0),
            bottom: Val::Px(0.0),
            ..default()
        },
        sliced(image, border),
    )
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let img = |path: &str| -> Handle<Image> {
        assets
            .load_builder()
            .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::nearest())
            .load(format!("ui/{path}.png"))
    };
    let display: Handle<Font> = assets.load("fonts/NotoSerifDisplay-Black.ttf");
    let ui = Ui {
        bold: assets.load("fonts/NotoSans-Bold.ttf"),
        regular: assets.load("fonts/NotoSans-Regular.ttf"),
        keycap: img("keycap"),
        items: [
            "soul_jar",
            "lava_potion",
            "cursed_skull",
            "matches",
            "scroll",
            "pepper",
        ]
        .map(|p| img(&format!("item_{p}"))),
        portraits: [
            "red_demon",
            "eye_beast",
            "hooded",
            "imp",
            "accountant",
            "skeleton",
            "glutton",
        ]
        .map(|k| img(&format!("portrait_{k}"))),
    };
    let (plank_img, parchment, ledger) = (img("plank"), img("parchment"), img("ledger"));
    let (i_day, i_quota, i_soul, i_clock, i_strike) = (
        img("icon_day"),
        img("icon_quota"),
        img("icon_soul"),
        img("icon_clock"),
        img("icon_strike"),
    );
    let (fuse, ember) = (img("fuse"), img("ember"));
    // TV güvenli alan yaklaşığı (DESIGN.md "Erişilebilirlik")
    let edge = Val::Percent(3.0);
    let top = Val::Percent(3.5);

    // sol üst: gün, kota, ihtar kafatasları
    commands.spawn((
        HudRoot,
        plank(Node {
            position_type: PositionType::Absolute,
            left: edge,
            top,
            ..column(4.0)
        }),
        children![
            bg(&plank_img, 14.0),
            (
                row(10.0),
                children![icon(&i_day, 40.0), text(Field::Day, &display, 30.0, BONE)]
            ),
            (
                row(10.0),
                children![
                    icon(&i_quota, 32.0),
                    text(Field::Quota, &ui.bold, 19.0, BONE)
                ]
            ),
            (
                Node {
                    margin: UiRect::top(Val::Px(2.0)),
                    ..row(4.0)
                },
                children![
                    (
                        Node {
                            margin: UiRect::right(Val::Px(6.0)),
                            ..default()
                        },
                        caption(Caption::Strikes, &ui.bold, 14.0)
                    ),
                    (icon(&i_strike, 26.0), StrikeSlot(1)),
                    (icon(&i_strike, 26.0), StrikeSlot(2)),
                    (icon(&i_strike, 26.0), StrikeSlot(3)),
                ]
            ),
        ],
    ));

    // sağ üst: kasa
    commands.spawn((
        HudRoot,
        plank(Node {
            position_type: PositionType::Absolute,
            right: edge,
            top,
            ..row(12.0)
        }),
        children![
            bg(&plank_img, 14.0),
            icon(&i_soul, 52.0),
            (
                column(0.0),
                children![
                    caption(Caption::Souls, &ui.bold, 14.0),
                    text(Field::Souls, &display, 38.0, EMBER)
                ]
            ),
        ],
    ));

    // üst orta: kapanışa kalan
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            top,
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            plank(row(8.0)),
            children![
                bg(&plank_img, 14.0),
                icon(&i_clock, 30.0),
                text(Field::Clock, &display, 22.0, BONE)
            ]
        )],
    ));

    // sol alt: eldeki ürün
    commands.spawn((
        plank(Node {
            position_type: PositionType::Absolute,
            left: edge,
            bottom: Val::Percent(4.0),
            ..row(10.0)
        }),
        Visibility::Hidden,
        HoldingBox,
        children![
            bg(&plank_img, 14.0),
            (icon(&ui.items[0], 44.0), HoldingIcon),
            (
                column(0.0),
                children![
                    caption(Caption::Holding, &ui.bold, 13.0),
                    text(Field::Holding, &ui.bold, 19.0, BONE)
                ]
            ),
        ],
    ));

    // nişangâh, hedef etiketi, kısa duyuru
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![
            (
                Node {
                    width: Val::Px(6.0),
                    height: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(BONE),
                BorderColor::all(Color::BLACK),
            ),
            (
                Node {
                    margin: UiRect::top(Val::Px(14.0)),
                    ..default()
                },
                children![floating(Field::AimLabel, &ui.bold, 18.0, BONE)]
            ),
            (
                Node {
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                },
                children![floating(Field::Popup, &display, 28.0, EMBER)]
            ),
        ],
    ));

    // konuşma fişi: portre + ad + replik + sabır fitili
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(62.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                width: Val::Px(760.0),
                max_width: Val::Percent(90.0),
                padding: UiRect::new(Val::Px(24.0), Val::Px(32.0), Val::Px(28.0), Val::Px(30.0)),
                column_gap: Val::Px(18.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            SpeechBox,
            children![
                bg(&parchment, 24.0),
                (
                    icon(&ui.portraits[0], 96.0),
                    Portrait,
                    Visibility::Inherited
                ),
                (
                    Node {
                        flex_grow: 1.0,
                        ..column(6.0)
                    },
                    children![
                        text(Field::Speaker, &ui.bold, 18.0, BLOOD_INK),
                        text(Field::Line, &ui.regular, 22.0, INK),
                        (
                            Node {
                                margin: UiRect::top(Val::Px(6.0)),
                                height: Val::Px(16.0),
                                ..row(8.0)
                            },
                            FuseRow,
                            children![
                                (
                                    Node {
                                        flex_grow: 1.0,
                                        height: Val::Px(8.0),
                                        ..default()
                                    },
                                    BackgroundColor(INK.with_alpha(0.18)),
                                    children![(
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Percent(100.0),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::End,
                                            ..default()
                                        },
                                        ImageNode::new(fuse).with_mode(NodeImageMode::Stretch),
                                        Fuse,
                                        children![(
                                            Node {
                                                width: Val::Px(16.0),
                                                height: Val::Px(16.0),
                                                margin: UiRect::right(Val::Px(-8.0)),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            ImageNode::new(ember)
                                        )],
                                    )],
                                ),
                                (icon(&i_clock, 18.0), FuseWarn, Visibility::Hidden),
                            ],
                        ),
                    ],
                ),
            ],
        )],
    ));

    // tuş ipuçları (her değişimde yeniden kurulur)
    commands.spawn((
        HudRoot,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(20.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(24.0),
            ..default()
        },
        HintRow,
    ));

    // gün sonu ve toptancı: defter sayfası
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.01, 0.0, 0.82)),
        Visibility::Hidden,
        ReportBox,
        children![(
            Node {
                min_width: Val::Px(560.0),
                padding: UiRect::axes(Val::Px(60.0), Val::Px(48.0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![
                bg(&ledger, 28.0),
                (
                    Node {
                        align_items: AlignItems::Center,
                        ..column(16.0)
                    },
                    children![
                        (
                            text(Field::ReportTitle, &display, 40.0, BLOOD_INK),
                            TextLayout::justify(Justify::Center)
                        ),
                        (
                            text(Field::Report, &ui.bold, 22.0, INK),
                            TextLayout::justify(Justify::Center)
                        ),
                    ],
                ),
            ],
        )],
    ));
    spawn_wholesale(&mut commands, &ui, &display, &img("card"), &i_soul);
    commands.insert_resource(ui);
}

/// Gece toptancısı: başlık ve kasa, altı ürün kartı (3×2), altta tuşlar.
/// Kart: tuş numarası ve stok, büyük ürün simgesi, ad, birim fiyat (akkor).
/// Parası yetmeyen kart soluk, stoğu biten kartta stok kan renginde.
fn spawn_wholesale(commands: &mut Commands, ui: &Ui, display: &Handle<Font>, plank: &Handle<Image>, soul: &Handle<Image>) {
    use crate::lang::WholesaleText as W;
    let wtext = |t: W, face: &Handle<Font>, px: f32, color: Color| (Text::new(""), font(face, px), TextColor(color), t);
    let keycap = |label: &str| {
        (
            Node {
                min_width: Val::Px(26.0),
                min_height: Val::Px(26.0),
                padding: UiRect::new(Val::Px(8.0), Val::Px(8.0), Val::Px(2.0), Val::Px(6.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            children![bg(&ui.keycap, 6.0), (Text::new(label), font(&ui.bold, 15.0), TextColor(INK))],
        )
    };
    let mut cards = Vec::new();
    for i in 0..6 {
        let card = commands
            .spawn((
                Node {
                    width: Val::Px(232.0),
                    padding: UiRect::all(Val::Px(16.0)),
                    ..column(6.0)
                },
                Card(i),
                RelativeCursorPosition::default(),
                Outline::new(Val::Px(2.0), Val::Px(0.0), Color::NONE),
                children![
                    bg(plank, 14.0),
                    (
                        Node { justify_content: JustifyContent::SpaceBetween, ..row(0.0) },
                        children![keycap(&(i + 1).to_string()), (Text::new(""), font(&ui.bold, 15.0), TextColor(BONE), CardStock(i))],
                    ),
                    (
                        Node { width: Val::Px(80.0), height: Val::Px(80.0), align_self: AlignSelf::Center, ..default() },
                        ImageNode::new(ui.items[i].clone()),
                        CardIcon(i),
                    ),
                    (Text::new(""), font(&ui.bold, 18.0), TextColor(BONE), CardName(i)),
                    (
                        Node { align_items: AlignItems::Baseline, ..row(8.0) },
                        children![
                            (Text::new(""), font(display, 28.0), TextColor(EMBER), CardPrice(i)),
                            wtext(W::Each, &ui.regular, 14.0, BONE.with_alpha(0.7)),
                        ],
                    ),
                ],
            ))
            .id();
        cards.push(card);
    }
    let grid = commands
        .spawn(Node { width: Val::Px(728.0), flex_wrap: FlexWrap::Wrap, column_gap: Val::Px(16.0), row_gap: Val::Px(12.0), ..row(16.0) })
        .add_children(&cards)
        .id();
    // yükseltmeler: bir kez alınır; 7, 8, 9, 0
    let mut ups = Vec::new();
    for (i, key) in ["7", "8", "9", "0"].into_iter().enumerate() {
        ups.push(
            commands
                .spawn((
                    Node { width: Val::Px(170.0), min_height: Val::Px(120.0), padding: UiRect::all(Val::Px(12.0)), ..column(4.0) },
                    UpgradeCard(i),
                    RelativeCursorPosition::default(),
                    Outline::new(Val::Px(2.0), Val::Px(0.0), Color::NONE),
                    children![
                        bg(plank, 14.0),
                        (
                            Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..row(0.0) },
                            children![keycap(key), (Text::new(""), font(display, 22.0), TextColor(EMBER), UpgradePrice(i))],
                        ),
                        (Text::new(""), font(&ui.bold, 16.0), TextColor(BONE), UpgradeName(i)),
                        (Text::new(""), font(&ui.regular, 13.0), TextColor(BONE.with_alpha(0.75)), UpgradeNote(i)),
                    ],
                ))
                .id(),
        );
    }
    let up_title = commands.spawn(wtext(W::Upgrades, &ui.bold, 14.0, BONE.with_alpha(0.7))).id();
    let up_row = commands.spawn(row(16.0)).add_children(&ups).id();
    let upgrades = commands
        .spawn(Node { width: Val::Px(728.0), ..column(6.0) })
        .add_children(&[up_title, up_row])
        .id();
    let header = commands
        .spawn((
            Node { width: Val::Px(728.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::End, ..row(0.0) },
            children![
                (column(0.0), children![wtext(W::Kicker, &ui.bold, 14.0, BONE.with_alpha(0.7)), wtext(W::Title, display, 42.0, BONE)]),
                (
                    Node { padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)), ..row(10.0) },
                    children![
                        bg(plank, 14.0),
                        icon(soul, 40.0),
                        (column(0.0), children![wtext(W::Till, &ui.bold, 13.0, BONE.with_alpha(0.7)), (Text::new(""), font(display, 30.0), TextColor(EMBER), Till)]),
                    ],
                ),
            ],
        ))
        .id();
    let verb = |t: W| (wtext(t, &ui.regular, 16.0, BONE), shadow());
    let footer = commands
        .spawn((
            Node { margin: UiRect::top(Val::Px(6.0)), ..row(26.0) },
            children![
                (row(8.0), children![keycap("1-6"), verb(W::BuyOne)]),
                (row(8.0), children![keycap("Shift"), verb(W::BuyFive)]),
                (row(8.0), children![keycap("7-0"), verb(W::BuyUpgrade)]),
                (row(8.0), children![verb(W::Click)]),
                (row(8.0), children![keycap("Enter"), verb(W::Open)]),
            ],
        ))
        .id();
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(14.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.01, 0.0, 0.86)),
            Visibility::Hidden,
            WholesaleBox,
        ))
        .add_children(&[header, grid, upgrades, footer]);
}

#[derive(Component)]
pub struct WholesaleBox;
/// Toptancı kartı; ürün `Product::ALL[i]`.
#[derive(Component)]
pub struct Card(pub usize);
#[derive(Component)]
pub struct CardStock(usize);
#[derive(Component)]
pub struct CardPrice(usize);
#[derive(Component)]
pub struct CardName(usize);
#[derive(Component)]
pub struct CardIcon(usize);
#[derive(Component)]
pub struct Till;
/// Yükseltme kartı; `Upgrade::ALL[i]`.
#[derive(Component)]
pub struct UpgradeCard(pub usize);
#[derive(Component)]
pub struct UpgradePrice(usize);
#[derive(Component)]
pub struct UpgradeName(usize);
#[derive(Component)]
pub struct UpgradeNote(usize);

/// Toptancı ekranının görünürlüğü ve kartları.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn wholesale_view(
    lang: Res<Lang>,
    shop: Res<ShopRes>,
    day_over: Res<DayOver>,
    wholesale: Res<crate::Wholesale>,
    screen: Res<crate::menu::Screen>,
    mut root: Single<&mut Visibility, With<WholesaleBox>>,
    mut texts: ParamSet<(
        Query<(&crate::lang::WholesaleText, &mut Text)>,
        Query<(&CardStock, &mut Text, &mut TextColor)>,
        Query<(&CardPrice, &mut Text, &mut TextColor)>,
        Query<(&CardName, &mut Text)>,
        Single<&mut Text, With<Till>>,
        Query<(&UpgradePrice, &mut Text, &mut TextColor)>,
        Query<(&UpgradeName, &mut Text)>,
        Query<(&UpgradeNote, &mut Text)>,
    )>,
    mut icons: Query<(&CardIcon, &mut ImageNode)>,
    mut cards: Query<(&Card, &RelativeCursorPosition, &mut Outline), Without<UpgradeCard>>,
    mut up_cards: Query<(&UpgradeCard, &RelativeCursorPosition, &mut Outline), Without<Card>>,
) {
    let on = *screen == crate::menu::Screen::Playing && day_over.0.is_some() && wholesale.0;
    show(&mut root, on);
    if !on {
        return;
    }
    let s = &shop.0;
    let lang = *lang;
    let set = |t: &mut Text, want: String| {
        if t.0 != want {
            t.0 = want;
        }
    };
    for (w, mut t) in &mut texts.p0() {
        set(&mut t, lang.wholesale_text(*w).to_string());
    }
    let product = |i: usize| crate::rules::Product::ALL[i];
    let afford = |i: usize| s.wallet >= product(i).wholesale();
    for (c, mut t, mut color) in &mut texts.p1() {
        let n = s.stock[c.0];
        color.0 = if n == 0 { BLOOD } else { BONE.with_alpha(0.8) };
        set(&mut t, lang.stock(n));
    }
    for (c, mut t, mut color) in &mut texts.p2() {
        // parası yetmeyen fiyat sönük; renk tek başına taşımasın diye simge de soluk
        color.0 = if afford(c.0) { EMBER } else { EMBER.with_alpha(0.35) };
        set(&mut t, product(c.0).wholesale().to_string());
    }
    for (c, mut t) in &mut texts.p3() {
        set(&mut t, lang.product(product(c.0)).to_string());
    }
    set(&mut texts.p4(), s.wallet.to_string());
    for (c, mut img) in &mut icons {
        let want = if afford(c.0) { Color::WHITE } else { Color::srgba(1.0, 1.0, 1.0, 0.35) };
        if img.color != want {
            img.color = want;
        }
    }
    for (c, cursor, mut outline) in &mut cards {
        // odak çerçevesi kemik: akkor yalnız paraya ayrılmış
        let want = if cursor.cursor_over() && afford(c.0) { BONE } else { Color::NONE };
        if outline.color != want {
            outline.color = want;
        }
    }
    let up = |i: usize| crate::rules::Upgrade::ALL[i];
    let can_buy = |i: usize| !s.has(up(i)) && s.wallet >= up(i).cost();
    for (c, mut t, mut color) in &mut texts.p5() {
        if s.has(up(c.0)) {
            color.0 = BONE;
            set(&mut t, lang.owned().to_string());
        } else {
            color.0 = if can_buy(c.0) { EMBER } else { EMBER.with_alpha(0.35) };
            set(&mut t, up(c.0).cost().to_string());
        }
    }
    for (c, mut t) in &mut texts.p6() {
        set(&mut t, lang.upgrade(up(c.0)).to_string());
    }
    for (c, mut t) in &mut texts.p7() {
        set(&mut t, lang.upgrade_note(up(c.0)).to_string());
    }
    for (c, cursor, mut outline) in &mut up_cards {
        let want = if cursor.cursor_over() && can_buy(c.0) { BONE } else { Color::NONE };
        if outline.color != want {
            outline.color = want;
        }
    }
}

/// Arayüz 1280×720 için ölçüldü; başka pencere boyutunda orantılı büyür/küçülür.
pub fn scale(window: Single<&Window>, mut ui_scale: ResMut<UiScale>) {
    let k = (window.width() / 1280.0)
        .min(window.height() / 720.0)
        .clamp(0.6, 3.0);
    if (ui_scale.0 - k).abs() > 0.01 {
        ui_scale.0 = k;
    }
}

pub fn captions(lang: Res<Lang>, mut q: Query<(&Caption, &mut Text)>) {
    for (c, mut t) in &mut q {
        let want = match c {
            Caption::Strikes => lang.strikes(),
            Caption::Souls => lang.souls(),
            Caption::Holding => lang.holding(),
        };
        if t.0 != want {
            t.0 = want.to_string();
        }
    }
}

/// "[R] Zam iste    [Sol tık] Ver" → (tuş, fiil) çiftleri.
fn parse_hint(s: &str) -> Vec<(&str, &str)> {
    s.split("    ")
        .filter_map(|seg| {
            let (key, verb) = seg.trim().strip_prefix('[')?.split_once(']')?;
            Some((key, verb.trim()))
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn hints(
    mut commands: Commands,
    ui: Res<Ui>,
    lang: Res<Lang>,
    holding: Res<Holding>,
    day_over: Res<DayOver>,
    customers: Query<&Customer>,
    orbs: Query<&crate::orb::Orb>,
    hint_row: Single<Entity, With<HintRow>>,
    story: Res<crate::story::Story>,
    mut last: Local<Option<String>>,
) {
    let want = if day_over.0.is_some() {
        String::new()
    } else if story.telling() {
        match *lang {
            Lang::Tr => "[Boşluk] Devam".to_string(),
            Lang::En => "[Space] Next".to_string(),
        }
    } else if customers.iter().any(|c| c.step == Step::Paying) {
        lang.pay_hint(orbs.iter().any(|o| o.inspecting)).to_string()
    } else {
        lang.hint(holding.product.is_some()).to_string()
    };
    if last.as_deref() == Some(want.as_str()) {
        return;
    }
    let mut parent = commands.entity(*hint_row);
    parent.despawn_children();
    for (key, verb) in parse_hint(&want) {
        parent.with_child((
            row(7.0),
            children![
                (
                    Node {
                        min_width: Val::Px(24.0),
                        min_height: Val::Px(26.0),
                        padding: UiRect::new(
                            Val::Px(8.0),
                            Val::Px(8.0),
                            Val::Px(2.0),
                            Val::Px(6.0)
                        ),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    children![
                        bg(&ui.keycap, 6.0),
                        (Text::new(key), font(&ui.bold, 14.0), TextColor(INK))
                    ],
                ),
                (
                    Text::new(verb),
                    font(&ui.regular, 16.0),
                    TextColor(BONE),
                    shadow()
                ),
            ],
        ));
    }
    *last = Some(want);
}

fn speaker_kind(lang: Lang, who: &str) -> Option<CustomerKind> {
    CustomerKind::ALL
        .into_iter()
        .find(|k| lang.customer(*k) == who)
}

fn show(v: &mut Visibility, on: bool) {
    let want = if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *v != want {
        *v = want;
    }
}

fn set_image(node: &mut ImageNode, want: &Handle<Image>) {
    if node.image != *want {
        node.image = want.clone();
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    lang: Res<Lang>,
    ui: Res<Ui>,
    shop: Res<ShopRes>,
    holding: Res<Holding>,
    aim: Res<Aim>,
    speech: Res<Speech>,
    popup: Res<Popup>,
    day_over: Res<DayOver>,
    wholesale: Res<crate::Wholesale>,
    customers: Query<&Customer>,
    mut texts: Query<(&Field, &mut Text, &mut TextColor)>,
    mut boxes: ParamSet<(
        Single<&mut Visibility, With<SpeechBox>>,
        Single<&mut Visibility, With<ReportBox>>,
        Single<&mut Visibility, With<HoldingBox>>,
        Single<&mut Visibility, With<FuseRow>>,
        Single<&mut Visibility, With<FuseWarn>>,
        Single<&mut Visibility, With<Portrait>>,
        Query<&mut Visibility, With<HudRoot>>,
    )>,
    mut images: ParamSet<(
        Single<&mut ImageNode, With<HoldingIcon>>,
        Single<&mut ImageNode, With<Portrait>>,
        Query<(&StrikeSlot, &mut ImageNode)>,
    )>,
    mut fuse: Single<&mut Node, With<Fuse>>,
    screen: Res<crate::menu::Screen>,
) {
    let s = &shop.0;
    let lang = *lang;
    let waiting = customers.iter().find(|c| c.step == Step::Waiting);
    for (field, mut text, mut color) in &mut texts {
        let value = match field {
            Field::Day => {
                // Kızıl Ay tehdit sayılır: kan rengi
                color.0 = if s.blood_moon { BLOOD } else { BONE };
                if s.blood_moon {
                    format!("{} {:02} · {}", lang.day(), s.day, lang.blood_moon())
                } else {
                    format!("{} {:02}", lang.day(), s.day)
                }
            }
            Field::Quota => {
                color.0 = if s.earned >= s.quota() { EMBER } else { BONE };
                format!("{} {} / {}", lang.quota(), s.earned, s.quota())
            }
            Field::Souls => s.wallet.to_string(),
            Field::Clock => {
                let left = s.time_left.ceil() as u32;
                color.0 = if left <= 20 { BLOOD } else { BONE };
                format!("{} {}:{:02}", lang.closing(), left / 60, left % 60)
            }
            Field::Holding => holding
                .product
                .map(|p| lang.product(p))
                .unwrap_or_default()
                .to_string(),
            Field::Speaker => speech.who.clone(),
            Field::Line => speech.line.clone(),
            Field::AimLabel => match *aim {
                Aim::Bin(p) => {
                    color.0 = if s.stock[p.index()] == 0 { BLOOD } else { BONE };
                    lang.bin_label(p, s.stock[p.index()])
                }
                Aim::Thief(_) => {
                    color.0 = BLOOD;
                    lang.thief_label().to_string()
                }
                Aim::Customer(e) => match customers.get(e) {
                    Ok(c) if c.step == Step::Waiting => {
                        color.0 = EMBER;
                        let m = crate::rules::MARKUPS[c.markup];
                        lang.offer(crate::rules::marked_up(c.order.price(), m), m)
                    }
                    _ => String::new(),
                },
                _ => String::new(),
            },
            Field::Popup => {
                // kazanç akkor, tehdit kan, tarafsız kemik
                color.0 = if popup.text.contains('+') {
                    EMBER
                } else if popup.text == lang.shooed() {
                    BONE
                } else {
                    BLOOD
                };
                popup.text.clone()
            }
            // sayfanın ilk satırı başlık (tek odak), gerisi defter gövdesi
            Field::ReportTitle | Field::Report => {
                let page = match day_over.0 {
                    Some(r) if !wholesale.0 => lang.day_over(&r),
                    _ => String::new(),
                };
                let (head, body) = page.split_once('\n').unwrap_or((page.as_str(), ""));
                if *field == Field::ReportTitle {
                    head.to_string()
                } else {
                    body.trim_start_matches('\n').to_string()
                }
            }
        };
        if text.0 != value {
            text.0 = value;
        }
    }

    let playing = *screen == crate::menu::Screen::Playing;
    let open = day_over.0.is_none();
    let frac = waiting.map(|c| (c.left / c.order.patience).clamp(0.0, 1.0));
    show(&mut boxes.p0(), open && !speech.line.is_empty());
    show(&mut boxes.p1(), playing && !open && !wholesale.0);
    show(&mut boxes.p2(), playing && open && holding.product.is_some());
    show(&mut boxes.p3(), frac.is_some());
    show(&mut boxes.p4(), frac.is_some_and(|f| f < 0.3));
    let w = Val::Percent(frac.unwrap_or(0.0) * 100.0);
    if fuse.width != w {
        fuse.width = w;
    }

    if let Some(p) = holding.product {
        set_image(&mut images.p0(), &ui.items[p.index()]);
    }
    // Mammon, yabancı ve iç ses yüzsüz: portre yalnız müşterilerde
    let kind = speaker_kind(lang, &speech.who);
    if let Some(k) = kind {
        set_image(&mut images.p1(), &ui.portraits[k.index()]);
    }
    show(&mut boxes.p5(), kind.is_some());
    // rapor ve eldeki ürün kendi koşuluyla; geri kalan kökler menüde gizli
    // gün sonu sayfaları kendi başlığını taşır; sayaç levhaları çekilir
    for mut v in &mut boxes.p6() {
        show(&mut v, playing && open);
    }
    for (slot, mut img) in &mut images.p2() {
        // dolu yuva kemik, boş yuva kararmış; renk tek kanal değil, yuva sayısı da okunur
        let want = if slot.0 <= s.strikes {
            Color::WHITE
        } else {
            Color::srgba(0.42, 0.3, 0.24, 0.85)
        };
        if img.color != want {
            img.color = want;
        }
    }
}
