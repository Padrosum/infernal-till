//! Tezgâh arkasındaki dükkâncı: fareyle bakar, WASD ile kulübe içinde
//! yürür, nişangâhla ürünü alır, müşteriye uzatır. Kulübenin sınırı tezgâh.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::customer::{Customer, Step};
use crate::lang::Lang;
use crate::rules::{Haggle, MARKUPS, Payment, Product};
use crate::sound::{Cue, Sfx};
use crate::world::{Bin, EYE, HOLD, Hands, Kit, MainCamera};
use crate::{Popup, ShopRes, Speech};

const SENSITIVITY: f32 = 0.0022;
const PITCH_MIN: f32 = -1.15;
const PITCH_MAX: f32 = 0.7;
const WALK_SPEED: f32 = 2.0;
/// Kulübenin içi (göz noktası için): tezgâha 0.25 m'den fazla yaklaşılmaz.
const ROOM_MIN: Vec2 = Vec2::new(-1.42, -0.08);
const ROOM_MAX: Vec2 = Vec2::new(1.42, 0.72);
/// Nişan menzilleri: raf elle, müşteri uzatarak.
const REACH_BIN: f32 = 2.0;
const REACH_CUSTOMER: f32 = 3.8;
/// İki adım arası yürünen yol (m).
const STRIDE: f32 = 0.62;

#[derive(Resource)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
    /// Göz noktası (yükseklik sabit).
    pub pos: Vec3,
    /// Son adımdan beri yürünen yol; baş sallanması ve ayak sesi için.
    stride: f32,
    /// Yürürken artan, durunca sönen sallanma gücü.
    sway: f32,
    walked: f32,
    /// Tezgâha inen yumruğun sarsıntısı (0..1), hızla söner.
    pub shake: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: -0.18,
            pos: EYE,
            stride: 0.0,
            sway: 0.0,
            walked: 0.0,
            shake: 0.0,
        }
    }
}

/// WASD: bakılan yöne göre yürüyüş, kulübe duvarlarına ve tezgâha çarpar.
pub fn walk(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut look: ResMut<Look>,
    mut sfx: ResMut<Sfx>,
    shot: Res<crate::Shot>,
) {
    if shot.active() {
        return;
    }
    let mut input = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        input.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) {
        input.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) {
        input.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) {
        input.x -= 1.0;
    }
    let dt = time.delta_secs();
    let moving = input != Vec2::ZERO;
    look.sway = (look.sway + if moving { dt * 4.0 } else { -dt * 5.0 }).clamp(0.0, 1.0);
    if !moving {
        return;
    }
    let (sin, cos) = look.yaw.sin_cos();
    let forward = Vec2::new(-sin, -cos);
    let right = Vec2::new(cos, -sin);
    let dir = (forward * input.y + right * input.x).normalize_or_zero();
    let before = look.pos;
    let next = (Vec2::new(before.x, before.z) + dir * WALK_SPEED * dt).clamp(ROOM_MIN, ROOM_MAX);
    look.pos = Vec3::new(next.x, EYE.y, next.y);
    let moved = (look.pos - before).length();
    look.walked += moved;
    look.stride += moved;
    if look.stride >= STRIDE {
        look.stride -= STRIDE;
        let pitch = 0.92 + (look.walked * 13.7).sin().abs() * 0.16;
        sfx.play(Cue::Step, 0.5, pitch);
    }
}

/// Nişangâhın üstündeki şey.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum Aim {
    #[default]
    Nothing,
    Bin(Product),
    Customer(Entity),
    Thief(Entity),
}

#[derive(Resource, Default)]
pub struct Holding {
    pub product: Option<Product>,
    model: Option<Entity>,
}

#[derive(Component)]
pub struct HeldModel;

/// Pencereye tıklayınca fare kilitlenir, Esc bırakır.
pub fn grab_cursor(
    mouse: Res<ButtonInput<MouseButton>>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
    shot: Res<crate::Shot>,
    day_over: Res<crate::DayOver>,
) {
    if shot.active() {
        return;
    }
    let Ok(mut cursor) = cursor.single_mut() else {
        return;
    };
    if mouse.just_pressed(MouseButton::Left) && cursor.grab_mode == CursorGrabMode::None && day_over.0.is_none() {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

/// Gün sonu ve toptancıda imleç serbest (kartlara tıklanır); dükkân açılınca kilitlenir.
pub fn report_cursor(
    day_over: Res<crate::DayOver>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
    shot: Res<crate::Shot>,
    mut was_over: Local<bool>,
) {
    let over = day_over.0.is_some();
    if shot.active() || over == *was_over {
        return;
    }
    *was_over = over;
    if let Ok(mut c) = cursor.single_mut() {
        c.grab_mode = if over { CursorGrabMode::None } else { CursorGrabMode::Locked };
        c.visible = over;
    }
}

pub fn look(
    time: Res<Time>,
    motion: Res<AccumulatedMouseMotion>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut look: ResMut<Look>,
    mut camera: Query<&mut Transform, With<MainCamera>>,
) {
    let grabbed = cursor
        .single()
        .is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if grabbed {
        look.yaw = (look.yaw - motion.delta.x * SENSITIVITY).rem_euclid(std::f32::consts::TAU);
        look.pitch = (look.pitch - motion.delta.y * SENSITIVITY).clamp(PITCH_MIN, PITCH_MAX);
    }
    if let Ok(mut t) = camera.single_mut() {
        // yürürken baş hafifçe iner kalkar ve yana yatar
        let phase = look.walked / STRIDE * std::f32::consts::PI;
        let bob = Vec3::Y * (phase.sin().abs() * 0.035 - 0.0175) * look.sway;
        // yumruk sarsıntısı: kısa, sönen titreşim
        let k = look.shake * look.shake;
        let jolt = Vec3::new((time.elapsed_secs() * 61.0).sin(), (time.elapsed_secs() * 47.0).cos(), 0.0) * 0.018 * k;
        look.shake = (look.shake - time.delta_secs() * 3.5).max(0.0);
        t.translation = look.pos + bob + jolt;
        t.rotation = Quat::from_euler(
            EulerRot::YXZ,
            look.yaw,
            look.pitch + (time.elapsed_secs() * 53.0).sin() * 0.012 * k,
            phase.cos() * 0.006 * look.sway,
        );
    }
}

fn ray_hits(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = center - origin;
    let along = oc.dot(dir);
    if along < 0.0 {
        return None;
    }
    let miss = (oc - dir * along).length_squared();
    (miss <= radius * radius).then_some(along)
}

pub fn aim(
    camera: Query<&GlobalTransform, With<MainCamera>>,
    bins: Query<(&Bin, &GlobalTransform)>,
    customers: Query<(Entity, &Customer, &GlobalTransform)>,
    thieves: Query<(Entity, &crate::thief::Thief, &GlobalTransform)>,
    mut aim: ResMut<Aim>,
) {
    let Ok(cam) = camera.single() else {
        return;
    };
    let (origin, dir) = (cam.translation(), cam.forward().as_vec3());
    let mut best = (f32::MAX, Aim::Nothing);
    for (bin, t) in &bins {
        if let Some(d) = ray_hits(origin, dir, t.translation() + Vec3::Y * 0.08, 0.16)
            && d < best.0
            && d < REACH_BIN
        {
            best = (d, Aim::Bin(bin.0));
        }
    }
    for (e, c, t) in &customers {
        if c.step != Step::Waiting {
            continue;
        }
        let (center, r) = c.hitbox();
        if let Some(d) = ray_hits(origin, dir, t.translation() + center, r)
            && d < best.0
            && d < REACH_CUSTOMER
        {
            best = (d, Aim::Customer(e));
        }
    }
    for (e, th, t) in &thieves {
        if let Some((center, r)) = th.hitbox(t.translation())
            && let Some(d) = ray_hits(origin, dir, center, r)
            && d < best.0
            && d < REACH_CUSTOMER
        {
            best = (d, Aim::Thief(e));
        }
    }
    if *aim != best.1 {
        *aim = best.1;
    }
}

pub fn interact(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    aim: Res<Aim>,
    lang: Res<Lang>,
    kit: Res<Kit>,
    camera: Query<Entity, With<MainCamera>>,
    mut holding: ResMut<Holding>,
    mut customers: Query<&mut Customer>,
    mut shop: ResMut<ShopRes>,
    mut speech: ResMut<Speech>,
    mut popup: ResMut<Popup>,
    shot: Res<crate::Shot>,
    mut sfx: ResMut<Sfx>,
) {
    let grabbed = cursor
        .single()
        .is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if !grabbed || shot.active() {
        return;
    }
    if mouse.just_pressed(MouseButton::Right) {
        if holding.product.is_some() {
            sfx.play(Cue::PutBack, 0.6, 1.0);
        }
        return_held(&mut commands, &mut holding, &mut shop);
        return;
    }
    // R: nişangâhtaki müşteriden istenen zammı değiştir (0 → 25 → 50 → 100 → 0)
    if keys.just_pressed(KeyCode::KeyR)
        && let Aim::Customer(e) = *aim
        && let Ok(mut c) = customers.get_mut(e)
    {
        c.markup = (c.markup + 1) % MARKUPS.len();
        sfx.play(Cue::Tick, 0.6, 0.8 + c.markup as f32 * 0.25);
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    match (*aim, holding.product) {
        (Aim::Bin(p), held) => {
            if held != Some(p) {
                return_held(&mut commands, &mut holding, &mut shop);
                if !shop.0.take(p) {
                    popup.show(lang.sold_out(p));
                    sfx.play(Cue::Wrong, 0.5, 1.2);
                    return;
                }
                if let Ok(cam) = camera.single() {
                    take(&mut commands, &kit, &mut holding, p, cam);
                    let pitch = match p {
                        Product::SoulJar => 1.0,
                        Product::LavaPotion => 1.25,
                        Product::CursedSkull => 0.7,
                        Product::BrimstoneMatches => 1.5,
                        Product::CurseScroll => 0.85,
                        Product::DevilPepper => 1.15,
                    };
                    sfx.play(Cue::Pickup, 0.7, pitch);
                }
            }
        }
        (Aim::Customer(e), Some(p)) => {
            let Ok(mut c) = customers.get_mut(e) else {
                return;
            };
            if c.order.accepts(p, c.given) {
                let order = c.order;
                // çoklu sipariş: ilk kalem tezgâha bırakılır, öbürü beklenir
                if order.extra.is_some() && c.given.is_none() {
                    c.given = Some(p);
                    drop_held(&mut commands, &mut holding);
                    popup.show(lang.one_more(order.remaining(c.given)));
                    sfx.play(Cue::PutBack, 0.7, 1.1);
                    return;
                }
                let markup = MARKUPS[c.markup];
                let who = lang.customer(order.kind);
                match shop.0.offer(&order, c.left, markup) {
                    Haggle::Accept(sale) => {
                        drop_held(&mut commands, &mut holding);
                        let roll = shop.0.roll(8);
                        match shop.0.payment(order.kind) {
                            Payment::Coins => {
                                shop.0.credit(sale, false);
                                c.step = Step::Leaving;
                                let gossip = crate::story::rumor(
                                    *lang,
                                    order.kind,
                                    shop.0.day,
                                    shop.0.roll(100),
                                );
                                let line = if markup > 0 {
                                    lang.haggle(order.kind, true, roll)
                                } else {
                                    gossip.clone().unwrap_or_else(|| {
                                        lang.thanks(order.kind, order.wants, roll)
                                    })
                                };
                                speech.say(
                                    who,
                                    line,
                                    if gossip.is_some() && markup == 0 {
                                        5.5
                                    } else {
                                        3.5
                                    },
                                );
                                popup.show(lang.sold(sale.price, sale.tip));
                                sfx.play(Cue::Sale, 0.8, 1.0);
                                sfx.play(Cue::Happy(order.kind), 0.75, 1.0);
                                c.act(crate::customer::Gesture::Happy);
                            }
                            Payment::Orb { fake } => {
                                // karar vermek için müşteri biraz daha bekler
                                c.left = c.left.max(10.0);
                                crate::orb::place(&mut commands, &kit, &mut c, sale, fake, None);
                                speech.say(who, lang.pays_with_orb(roll).to_string(), 99.0);
                                c.act(crate::customer::Gesture::Offer);
                                sfx.play(Cue::PutBack, 0.7, 1.4);
                            }
                        }
                    }
                    Haggle::Refuse => {
                        // ürün elde kalır, zam sıfırlanır, sabır yanar
                        c.markup = 0;
                        c.left = (c.left - 5.0).max(0.5);
                        let line = lang.haggle(order.kind, false, shop.0.roll(8));
                        speech.say(who, line, 3.5);
                        sfx.play(Cue::Angry(order.kind), 0.8, 1.0);
                        c.act(crate::customer::Gesture::Angry);
                    }
                    Haggle::StormOff => {
                        c.step = Step::Leaving;
                        if let Some(g) = c.given.take() {
                            shop.0.put_back(g);
                        }
                        let line = lang.walked_out(order.kind, order.wants, shop.0.roll(8));
                        speech.say(who, line, 3.5);
                        sfx.play(Cue::Wrong, 0.6, 0.8);
                        sfx.play(Cue::Angry(order.kind), 0.9, 0.9);
                        c.act(crate::customer::Gesture::StormOff);
                    }
                }
            } else {
                c.left = (c.left - 4.0).max(0.5);
                let line = lang.wrong(c.order.kind, c.order.remaining(c.given), shop.0.roll(8));
                speech.say(lang.customer(c.order.kind), line, 3.0);
                sfx.play(Cue::Wrong, 0.6, 1.0);
                sfx.play(Cue::Angry(c.order.kind), 0.8, 1.0);
                c.act(crate::customer::Gesture::Angry);
            }
        }
        _ => {}
    }
}

pub fn take(commands: &mut Commands, kit: &Kit, holding: &mut Holding, p: Product, camera: Entity) {
    let model = commands
        .spawn((
            HeldModel,
            WorldAssetRoot(kit.product(p)),
            Transform::from_translation(HOLD),
            ChildOf(camera),
        ))
        .id();
    holding.product = Some(p);
    holding.model = Some(model);
}

/// Eldekini rafa geri koy: stoğa döner.
fn return_held(commands: &mut Commands, holding: &mut Holding, shop: &mut ShopRes) {
    if let Some(p) = holding.product {
        shop.0.put_back(p);
    }
    drop_held(commands, holding);
}

/// Eldeki ürün müşteriye geçti (stoktan zaten düşmüştü).
pub fn drop_held(commands: &mut Commands, holding: &mut Holding) {
    if let Some(m) = holding.model.take() {
        commands.entity(m).despawn();
    }
    holding.product = None;
}

/// Eldeki ürün ve eller hafifçe sallanır; eller yalnız bir şey tutarken görünür.
pub fn bob_held(
    time: Res<Time>,
    holding: Res<Holding>,
    mut held: Query<&mut Transform, (With<HeldModel>, Without<Hands>)>,
    mut hands: Query<(&mut Transform, &mut Visibility), With<Hands>>,
) {
    let t = time.elapsed_secs();
    let bob = Vec3::Y * (t * 2.2).sin() * 0.006;
    for mut tr in &mut held {
        tr.translation = HOLD + bob;
        tr.rotation = Quat::from_rotation_y(0.3 + (t * 0.8).sin() * 0.05);
    }
    for (mut tr, mut vis) in &mut hands {
        tr.translation = bob;
        let want = if holding.product.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
    }
}
