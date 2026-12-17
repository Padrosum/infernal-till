//! Ekran yazıları: gün, kota, ruh, saat, elindeki ürün, konuşma kutusu,
//! nişangâh ve gün sonu raporu. Arayüz tuvalin dışında, tam çözünürlükte.

use bevy::prelude::*;

use crate::customer::Customer;
use crate::lang::Lang;
use crate::player::{Aim, Holding};
use crate::{DayOver, Popup, ShopRes, Speech};

const INK: Color = Color::srgb(0.96, 0.92, 0.84);
const BLOOD: Color = Color::srgb(0.95, 0.25, 0.18);
const GOLD: Color = Color::srgb(1.0, 0.8, 0.3);
const SHADOW: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

#[derive(Resource)]
pub struct Fonts {
    display: Handle<Font>,
    bold: Handle<Font>,
    regular: Handle<Font>,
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
    Hint,
    Popup,
    Report,
}

#[derive(Component)]
pub struct SpeechBox;

#[derive(Component)]
pub struct ReportBox;

#[derive(Component)]
pub struct Patience;

fn font(face: &Handle<Font>, px: f32) -> TextFont {
    TextFont { font: face.clone().into(), font_size: FontSize::Px(px), ..default() }
}

fn label(field: Field, face: &Handle<Font>, px: f32, color: Color) -> impl Bundle {
    (Text::new(""), font(face, px), TextColor(color), TextShadow { offset: Vec2::splat(2.0), color: SHADOW }, field)
}

fn abs(left: Val, top: Val, right: Val, bottom: Val) -> Node {
    Node { position_type: PositionType::Absolute, left, top, right, bottom, ..default() }
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>) {
    let fonts = Fonts {
        display: assets.load("fonts/NotoSerifDisplay-Black.ttf"),
        bold: assets.load("fonts/NotoSans-Bold.ttf"),
        regular: assets.load("fonts/NotoSans-Regular.ttf"),
    };
    let auto = Val::Auto;

    commands.spawn((abs(Val::Px(28.0), Val::Px(20.0), auto, auto), label(Field::Day, &fonts.display, 34.0, INK)));
    commands.spawn((abs(Val::Px(28.0), Val::Px(64.0), auto, auto), label(Field::Quota, &fonts.bold, 22.0, INK)));
    commands.spawn((abs(auto, Val::Px(20.0), Val::Px(28.0), auto), label(Field::Souls, &fonts.display, 34.0, GOLD)));
    commands.spawn((
        Node { position_type: PositionType::Absolute, top: Val::Px(22.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() },
        children![label(Field::Clock, &fonts.bold, 20.0, INK)],
    ));
    commands.spawn((abs(Val::Px(28.0), auto, auto, Val::Px(24.0)), label(Field::Holding, &fonts.bold, 20.0, INK)));

    // nişangâh ve hedef yazısı
    commands.spawn((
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
            (Node { width: Val::Px(6.0), height: Val::Px(6.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(INK)),
            (Node { margin: UiRect::top(Val::Px(14.0)), ..default() }, children![label(Field::AimLabel, &fonts.bold, 18.0, GOLD)]),
            (Node { margin: UiRect::top(Val::Px(6.0)), ..default() }, children![label(Field::Popup, &fonts.display, 28.0, GOLD)]),
        ],
    ));

    // konuşma kutusu
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(56.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![(
            Node {
                max_width: Val::Px(760.0),
                padding: UiRect::axes(Val::Px(22.0), Val::Px(14.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.02, 0.02, 0.72)),
            SpeechBox,
            children![
                label(Field::Speaker, &fonts.bold, 20.0, BLOOD),
                label(Field::Line, &fonts.regular, 22.0, INK),
                (
                    Node { height: Val::Px(4.0), width: Val::Percent(100.0), ..default() },
                    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)),
                    children![(Node { height: Val::Percent(100.0), width: Val::Percent(100.0), ..default() }, BackgroundColor(BLOOD), Patience)],
                ),
            ],
        )],
    ));
    commands.spawn((
        Node { position_type: PositionType::Absolute, bottom: Val::Px(20.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() },
        children![label(Field::Hint, &fonts.regular, 16.0, Color::srgba(0.96, 0.92, 0.84, 0.7))],
    ));

    // gün sonu raporu
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.0, 0.0, 0.8)),
        Visibility::Hidden,
        ReportBox,
        children![(label(Field::Report, &fonts.display, 30.0, INK), TextLayout::justify(Justify::Center))],
    ));
    commands.insert_resource(fonts);
}

pub fn update(
    lang: Res<Lang>,
    shop: Res<ShopRes>,
    holding: Res<Holding>,
    aim: Res<Aim>,
    speech: Res<Speech>,
    popup: Res<Popup>,
    day_over: Res<DayOver>,
    wholesale: Res<crate::Wholesale>,
    customers: Query<&Customer>,
    orbs: Query<&crate::orb::Orb>,
    mut texts: Query<(&Field, &mut Text, &mut TextColor)>,
    mut speech_box: Query<&mut Visibility, (With<SpeechBox>, Without<ReportBox>)>,
    mut report_box: Query<&mut Visibility, (With<ReportBox>, Without<SpeechBox>)>,
    mut patience: Query<(&mut Node, &mut BackgroundColor), With<Patience>>,
) {
    let s = &shop.0;
    let waiting = customers.iter().find(|c| c.step == crate::customer::Step::Waiting);
    for (field, mut text, mut color) in &mut texts {
        let value = match field {
            Field::Day => format!("{}: {:02}", lang.day(), s.day),
            Field::Quota => {
                color.0 = if s.earned >= s.quota() { GOLD } else { INK };
                let strikes = if s.strikes > 0 {
                    format!("   {} {}/{}", lang.strikes(), s.strikes, crate::rules::MAX_STRIKES)
                } else {
                    String::new()
                };
                format!("{}: {} / {} {}{strikes}", lang.quota(), s.earned, s.quota(), lang.souls())
            }
            Field::Souls => format!("{}: {}", lang.souls(), s.wallet),
            Field::Clock => {
                let left = s.time_left.ceil() as u32;
                color.0 = if left <= 20 { BLOOD } else { INK };
                format!("{} {}:{:02}", lang.closing(), left / 60, left % 60)
            }
            Field::Holding => format!(
                "{}: {}",
                lang.holding(),
                holding.product.map(|p| lang.product(p)).unwrap_or(lang.nothing())
            ),
            Field::Speaker => speech.who.clone(),
            Field::Line => speech.line.clone(),
            Field::AimLabel => match *aim {
                crate::player::Aim::Bin(p) => lang.bin_label(p, s.stock[p.index()]),
                crate::player::Aim::Thief(_) => lang.thief_label().to_string(),
                crate::player::Aim::Customer(e) => match customers.get(e) {
                    Ok(c) if c.step == crate::customer::Step::Waiting => {
                        let m = crate::rules::MARKUPS[c.markup];
                        lang.offer(crate::rules::marked_up(c.order.wants.price(), m), m)
                    }
                    _ => String::new(),
                },
                _ => String::new(),
            },
            Field::Hint => {
                if customers.iter().any(|c| c.step == crate::customer::Step::Paying) {
                    lang.pay_hint(orbs.iter().any(|o| o.inspecting)).to_string()
                } else {
                    lang.hint(holding.product.is_some()).to_string()
                }
            }
            Field::Popup => popup.text.clone(),
            Field::Report => match day_over.0 {
                Some(_) if wholesale.0 => lang.wholesale(s),
                Some(r) => lang.day_over(&r),
                None => String::new(),
            },
        };
        if text.0 != value {
            text.0 = value;
        }
    }
    if let Ok(mut v) = speech_box.single_mut() {
        let want = if speech.line.is_empty() { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
    if let Ok(mut v) = report_box.single_mut() {
        let want = if day_over.0.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
    if let Ok((mut node, mut bg)) = patience.single_mut() {
        let frac = waiting.map(|c| (c.left / c.order.patience).clamp(0.0, 1.0)).unwrap_or(0.0);
        node.width = Val::Percent(frac * 100.0);
        bg.0 = if frac < 0.3 { BLOOD } else { GOLD };
    }
}
