//! Müşteriler: mağaranın derinliğinden yürüyüp gelir, tezgâhta sabırla
//! (ya da sabırsızca) bekler, alır ya da söylenerek gider.

use bevy::prelude::*;

use crate::lang::Lang;
use crate::rules::{CustomerKind, Order};
use crate::sound::{Cue, Sfx};
use crate::world::{Kit, SERVE_SPOT};
use crate::{DayOver, ShopRes, Speech};

const ENTRY: Vec3 = Vec3::new(0.6, 0.0, -10.0);
const EXIT: Vec3 = Vec3::new(7.0, 0.0, -9.0);
const WALK_SPEED: f32 = 2.1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Arriving,
    Waiting,
    /// Ürünü aldı, tezgâhtaki ruh küresinin kabulünü bekliyor.
    Paying,
    Leaving,
}

/// Küreyle ödemede bekleyen satış.
#[derive(Clone, Copy, Debug)]
pub struct Pending {
    pub sale: crate::rules::Sale,
    pub fake: Option<crate::rules::Flaw>,
    pub orb: Entity,
}

#[derive(Component)]
pub struct Customer {
    pub order: Order,
    pub left: f32,
    pub step: Step,
    /// Sorulan zam: `rules::MARKUPS` içindeki sıra (0 = zamsız).
    pub markup: usize,
    pub pending: Option<Pending>,
    phase: f32,
    /// Son ayak sesinden beri yürünen yol.
    stride: f32,
}

impl Customer {
    /// Nişan alınacak gövde merkezi ve yarıçapı.
    pub fn hitbox(&self) -> (Vec3, f32) {
        match self.order.kind {
            CustomerKind::RedDemon => (Vec3::Y * 1.5, 0.65),
            CustomerKind::EyeBeast => (Vec3::Y * 1.0, 0.65),
            CustomerKind::Hooded => (Vec3::Y * 1.4, 0.5),
            CustomerKind::Imp => (Vec3::Y * 1.45, 0.45),
            CustomerKind::Accountant => (Vec3::Y * 1.45, 0.5),
            CustomerKind::Skeleton => (Vec3::Y * 1.4, 0.45),
            CustomerKind::Glutton => (Vec3::Y * 1.3, 0.75),
        }
    }
}

/// glTF içindeki "Head" eklemi; sahibi olan müşteri ve dinlenme dönüşü.
#[derive(Component)]
pub struct HeadJoint {
    owner: Entity,
    rest: Quat,
}

#[derive(Resource)]
pub struct Queue {
    pub wait: f32,
}

pub fn setup(mut commands: Commands) {
    commands.insert_resource(Queue { wait: 1.5 });
}

/// Modeller +Z'ye (oyuncuya) bakar; yürürken gittiği yöne döner.
fn facing(dir: Vec3) -> Quat {
    Transform::IDENTITY.looking_to(-dir, Vec3::Y).rotation
}

fn spawn_customer(commands: &mut Commands, kit: &Kit, order: Order, phase: f32) {
    commands.spawn((
        Customer {
            order,
            left: order.patience,
            step: Step::Arriving,
            markup: 0,
            pending: None,
            phase,
            stride: 0.0,
        },
        WorldAssetRoot(kit.customer(order.kind)),
        Transform::from_translation(ENTRY).with_rotation(facing(SERVE_SPOT - ENTRY)),
    ));
}

/// Yeni yüklenen modellerde "Head" düğümünü bulup müşterisine bağlar.
pub fn find_heads(
    mut commands: Commands,
    names: Query<(Entity, &Name, &Transform), Added<Name>>,
    parents: Query<&ChildOf>,
    customers: Query<(), With<Customer>>,
) {
    for (e, name, t) in &names {
        if name.as_str() != "Head" {
            continue;
        }
        let mut cur = e;
        while let Ok(p) = parents.get(cur) {
            cur = p.parent();
            if customers.contains(cur) {
                commands.entity(e).insert(HeadJoint {
                    owner: cur,
                    rest: t.rotation,
                });
                break;
            }
        }
    }
}

/// Müşteri akışı: kuyruk sayacı, yürüme, bekleme, sabır, ayrılma.
pub fn flow(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<Kit>,
    lang: Res<Lang>,
    mut queue: ResMut<Queue>,
    mut shop: ResMut<ShopRes>,
    day_over: Res<DayOver>,
    mut speech: ResMut<Speech>,
    mut customers: Query<(Entity, &mut Customer, &mut Transform)>,
    shot: Res<crate::Shot>,
    mut sfx: ResMut<Sfx>,
    listener: Query<&GlobalTransform, With<crate::world::MainCamera>>,
    story: Res<crate::story::Story>,
) {
    let ear = listener
        .single()
        .map(|t| t.translation())
        .unwrap_or(crate::world::EYE);
    let dt = time.delta_secs();
    let open = shop.0.open() && day_over.0.is_none() && !story.telling();
    // tezgâh boşalınca (önceki müşteri çıkışa yürürken) sıradaki yola çıkar
    let counter_free = customers.iter().all(|(_, c, _)| c.step == Step::Leaving);
    if open && counter_free {
        queue.wait -= dt;
        if queue.wait <= 0.0 {
            let mut order = shop.0.next_order();
            if let Some(kind) = shot.forced_kind() {
                // çekimde istenen tip (varsayılan: referans görseldeki kızıl iblis)
                order = Order {
                    kind,
                    wants: crate::rules::Product::SoulJar,
                    patience: kind.patience(),
                };
            }
            spawn_customer(&mut commands, &kit, order, time.elapsed_secs());
            queue.wait = shop.0.next_gap();
        }
    }

    for (entity, mut c, mut t) in &mut customers {
        // yürüyen müşterinin ağır adımları; uzaktan kısık
        if !matches!(c.step, Step::Waiting | Step::Paying) {
            c.stride += WALK_SPEED * dt;
            if c.stride >= 0.8 {
                c.stride -= 0.8;
                let near = 1.0 / (1.0 + (t.translation - ear).length() * 0.35);
                let weight = match c.order.kind {
                    CustomerKind::RedDemon | CustomerKind::Accountant => 1.0,
                    CustomerKind::EyeBeast => 1.25,
                    CustomerKind::Glutton => 1.5,
                    CustomerKind::Skeleton => 0.7,
                    CustomerKind::Hooded | CustomerKind::Imp => 0.0, // süzülür / uçar
                };
                sfx.play(
                    Cue::CustomerStep,
                    0.9 * near * weight,
                    1.0 / weight.max(0.8),
                );
            }
        }
        match c.step {
            Step::Arriving => {
                if walk(&mut t, SERVE_SPOT, dt) {
                    c.step = Step::Waiting;
                    t.rotation = Quat::IDENTITY;
                    speech.say(
                        lang.customer(c.order.kind),
                        lang.ask(c.order.kind, c.order.wants, shop.0.roll(8)),
                        99.0,
                    );
                    sfx.play(Cue::Ask(c.order.kind), 0.8, 1.0);
                }
            }
            Step::Waiting => {
                c.left -= dt;
                if c.left <= 0.0 || !open {
                    c.step = Step::Leaving;
                    if open {
                        shop.0.lose_customer();
                        let line = lang.walked_out(c.order.kind, c.order.wants, shop.0.roll(8));
                        speech.say(lang.customer(c.order.kind), line, 3.5);
                        sfx.play(Cue::Angry(c.order.kind), 0.8, 0.9);
                    }
                }
            }
            Step::Paying => {
                // karar uzarsa müşteri küreyi bırakıp gider: kabul sayılır
                c.left -= dt;
                if (c.left <= 0.0 || !open)
                    && let Some(p) = c.pending.take()
                {
                    shop.0.credit(p.sale, p.fake.is_some());
                    commands.entity(p.orb).despawn();
                    c.step = Step::Leaving;
                }
            }
            Step::Leaving => {
                if walk(&mut t, EXIT, dt) {
                    commands.entity(entity).despawn();
                }
            }
        }
    }
}

/// Hedefe yürür, yüzünü gittiği yöne çevirir. Varınca `true`.
fn walk(t: &mut Transform, to: Vec3, dt: f32) -> bool {
    let d = to - t.translation;
    let step = WALK_SPEED * dt;
    if d.length() <= step {
        t.translation = to;
        return true;
    }
    let dir = d.normalize();
    t.translation += dir * step;
    t.rotation = t.rotation.slerp(facing(dir), (dt * 8.0).min(1.0));
    false
}

/// Yürürken sallanma, beklerken nefes ve sabırsızlıkta baş sallama.
pub fn animate(
    time: Res<Time>,
    customers: Query<&Customer>,
    mut heads: Query<(&HeadJoint, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (joint, mut head) in &mut heads {
        let Ok(c) = customers.get(joint.owner) else {
            continue;
        };
        let ph = t + c.phase;
        let rush = 1.0 - (c.left / c.order.patience).clamp(0.0, 1.0);
        let (roll, nod) = match c.step {
            Step::Waiting => (
                (ph * (2.0 + rush * 10.0)).sin() * 0.05 * (0.4 + rush * 2.5),
                (ph * 1.3).sin() * 0.05,
            ),
            _ => ((ph * 6.0).sin() * 0.05, (ph * 12.0).sin() * 0.04),
        };
        head.rotation = joint.rest * Quat::from_rotation_z(roll) * Quat::from_rotation_x(nod);
    }
}
