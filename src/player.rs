//! Tezgâh arkasındaki dükkâncı: fareyle bakar, nişangâhla ürünü alır,
//! müşteriye uzatır. Yürümek yok; dükkânın sınırı tezgâh.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::customer::{Customer, Step};
use crate::lang::Lang;
use crate::rules::Product;
use crate::world::{Bin, Hands, Kit, MainCamera, EYE, HOLD};
use crate::{Popup, ShopRes, Speech};

const SENSITIVITY: f32 = 0.0022;
const YAW_LIMIT: f32 = 1.75;
const PITCH_MIN: f32 = -1.15;
const PITCH_MAX: f32 = 0.7;

#[derive(Resource)]
pub struct Look {
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self { yaw: 0.0, pitch: -0.18 }
    }
}

/// Nişangâhın üstündeki şey.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum Aim {
    #[default]
    Nothing,
    Bin(Product),
    Customer(Entity),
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
    keys: Res<ButtonInput<KeyCode>>,
    mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>,
    shot: Res<crate::Shot>,
) {
    if shot.active() {
        return;
    }
    let Ok(mut cursor) = cursor.single_mut() else {
        return;
    };
    if mouse.just_pressed(MouseButton::Left) && cursor.grab_mode == CursorGrabMode::None {
        cursor.grab_mode = CursorGrabMode::Locked;
        cursor.visible = false;
    }
    if keys.just_pressed(KeyCode::Escape) {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}

pub fn look(
    motion: Res<AccumulatedMouseMotion>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    mut look: ResMut<Look>,
    mut camera: Query<&mut Transform, With<MainCamera>>,
) {
    let grabbed = cursor.single().is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if grabbed {
        look.yaw = (look.yaw - motion.delta.x * SENSITIVITY).clamp(-YAW_LIMIT, YAW_LIMIT);
        look.pitch = (look.pitch - motion.delta.y * SENSITIVITY).clamp(PITCH_MIN, PITCH_MAX);
    }
    if let Ok(mut t) = camera.single_mut() {
        t.translation = EYE;
        t.rotation = Quat::from_euler(EulerRot::YXZ, look.yaw, look.pitch, 0.0);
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
        {
            best = (d, Aim::Customer(e));
        }
    }
    if *aim != best.1 {
        *aim = best.1;
    }
}

pub fn interact(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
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
) {
    let grabbed = cursor.single().is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if !grabbed || shot.active() {
        return;
    }
    if mouse.just_pressed(MouseButton::Right) {
        drop_held(&mut commands, &mut holding);
        return;
    }
    if !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    match (*aim, holding.product) {
        (Aim::Bin(p), held) => {
            if held != Some(p) {
                drop_held(&mut commands, &mut holding);
                if let Ok(cam) = camera.single() {
                    take(&mut commands, &kit, &mut holding, p, cam);
                }
            }
        }
        (Aim::Customer(e), Some(p)) => {
            let Ok(mut c) = customers.get_mut(e) else {
                return;
            };
            if c.order.wants == p {
                let order = c.order;
                let sale = shop.0.sell(&order, c.left);
                c.step = Step::Leaving;
                speech.say(lang.customer(order.kind), lang.thanks(order.kind).to_string(), 3.0);
                popup.show(lang.sold(sale.price, sale.tip));
                drop_held(&mut commands, &mut holding);
            } else {
                c.left = (c.left - 4.0).max(0.5);
                speech.say(lang.customer(c.order.kind), lang.wrong(c.order.kind).to_string(), 2.5);
            }
        }
        _ => {}
    }
}

pub fn take(commands: &mut Commands, kit: &Kit, holding: &mut Holding, p: Product, camera: Entity) {
    let model = commands
        .spawn((HeldModel, WorldAssetRoot(kit.product(p)), Transform::from_translation(HOLD), ChildOf(camera)))
        .id();
    holding.product = Some(p);
    holding.model = Some(model);
}

fn drop_held(commands: &mut Commands, holding: &mut Holding) {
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
        let want = if holding.product.is_some() { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
}
