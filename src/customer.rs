//! Müşteriler: mağaranın derinliğinden yürüyüp gelir, tezgâhta sabırla
//! (ya da sabırsızca) bekler, alır ya da söylenerek gider.

use bevy::prelude::*;

use crate::lang::Lang;
use crate::rules::{CustomerKind, Order, Product};
use crate::sound::{Cue, Sfx};
use crate::world::{Kit, SERVE_SPOT};
use crate::{DayOver, ShopRes, Speech};

const ENTRY: Vec3 = Vec3::new(0.6, 0.0, -10.0);
const EXIT: Vec3 = Vec3::new(7.0, 0.0, -9.0);
const WALK_SPEED: f32 = 2.1;
/// Kuyrukta bekleme yeri: tezgâhtakinin arkasında, görünsün diye biraz yanda.
const QUEUE_SPOT: Vec3 = Vec3::new(1.45, 0.0, -3.7);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Kuyruk yerine yürüyor.
    ToQueue,
    /// Tezgâh dolu, arkada bekliyor (sabrı yarı hızla azalır).
    Queued,
    /// Tezgâha yürüyor.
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

/// Olaylara verilen beden tepkisi; birkaç saniye sürer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesture {
    /// Tezgâha varınca istediği ürünün rafını gösterir.
    Point,
    /// Ruh küresini uzatır.
    Offer,
    /// Memnun: kollar havaya, baş sallar.
    Happy,
    /// Kızgın: yumruğu tezgâha indirir (dükkân sarsılır).
    Angry,
    /// Çekip giderken yumruk sallar.
    StormOff,
}

impl Gesture {
    pub fn duration(self) -> f32 {
        match self {
            Gesture::Point => 1.4,
            Gesture::Offer => 1.2,
            Gesture::Happy => 1.3,
            Gesture::Angry => 1.1,
            Gesture::StormOff => 2.5,
        }
    }
}

/// Yumruğun tezgâha indiği an (sn).
const SLAM_AT: f32 = 0.42;

#[derive(Component)]
pub struct Customer {
    pub order: Order,
    pub left: f32,
    pub step: Step,
    /// Sorulan zam: `rules::MARKUPS` içindeki sıra (0 = zamsız).
    pub markup: usize,
    pub pending: Option<Pending>,
    /// Süren hareket ve başlangıcından beri geçen süre.
    pub gesture: Option<(Gesture, f32)>,
    /// Çoklu siparişte tezgâha bırakılmış ilk kalem.
    pub given: Option<Product>,
    phase: f32,
    /// Son ayak sesinden beri yürünen yol.
    stride: f32,
}

impl Customer {
    pub fn act(&mut self, g: Gesture) {
        self.gesture = Some((g, 0.0));
    }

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

/// Modeldeki hareketli eklem (Blender `rigkit.rig`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Part {
    Head,
    Jaw,
    ArmL,
    ArmR,
    WingL,
    WingR,
}

impl Part {
    fn from_name(name: &str) -> Option<Part> {
        Some(match name {
            "Head" => Part::Head,
            "Jaw" => Part::Jaw,
            "ArmL" => Part::ArmL,
            "ArmR" => Part::ArmR,
            "WingL" => Part::WingL,
            "WingR" => Part::WingR,
            _ => return None,
        })
    }
}

/// glTF içindeki eklem; sahibi (müşteri ya da hırsız imp) ve dinlenme dönüşü.
#[derive(Component)]
pub struct Joint {
    owner: Entity,
    part: Part,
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

fn spawn_customer(commands: &mut Commands, kit: &Kit, order: Order, phase: f32, step: Step) {
    commands.spawn((
        Customer {
            order,
            left: order.patience,
            step,
            markup: 0,
            pending: None,
            gesture: None,
            given: None,
            phase,
            stride: 0.0,
        },
        WorldAssetRoot(kit.customer(order.kind)),
        Transform::from_translation(ENTRY).with_rotation(facing(SERVE_SPOT - ENTRY)),
    ));
}

/// Yeni yüklenen modelde eklemleri bulur.
pub fn find_joints(
    mut commands: Commands,
    names: Query<(Entity, &Name, &Transform), Added<Name>>,
    parents: Query<&ChildOf>,
    owners: Query<(), Or<(With<Customer>, With<crate::thief::Thief>)>>,
) {
    for (e, name, t) in &names {
        let Some(part) = Part::from_name(name.as_str()) else {
            continue;
        };
        if let Some(owner) = parents.iter_ancestors(e).find(|a| owners.contains(*a)) {
            commands.entity(e).insert(Joint {
                owner,
                part,
                rest: t.rotation,
            });
        }
    }
}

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
    mut look: ResMut<crate::player::Look>,
) {
    let ear = listener
        .single()
        .map(|t| t.translation())
        .unwrap_or(crate::world::EYE);
    let dt = time.delta_secs();
    let open = shop.0.open() && day_over.0.is_none() && !story.telling();
    // tezgâhta biri, arkasında en çok biri: yer varsa sıradaki yola çıkar
    let at_counter = |s: Step| matches!(s, Step::Arriving | Step::Waiting | Step::Paying);
    let counter_taken = customers.iter().any(|(_, c, _)| at_counter(c.step));
    let present = customers.iter().filter(|(_, c, _)| c.step != Step::Leaving).count();
    // tezgâh boşaldıysa kuyruktaki öne geçer
    if !counter_taken
        && let Some((_, mut c, _)) = customers
            .iter_mut()
            .find(|(_, c, _)| matches!(c.step, Step::Queued | Step::ToQueue))
    {
        c.step = Step::Arriving;
    }
    if open && present < 2 {
        queue.wait -= dt;
        if queue.wait <= 0.0 {
            let mut order = shop.0.next_order();
            if let Some(kind) = shot.forced_kind() {
                // çekimde istenen tip (varsayılan: referans görseldeki kızıl iblis)
                order = Order::single(kind, crate::rules::Product::SoulJar, kind.patience());
            }
            let step = if counter_taken || present > 0 { Step::ToQueue } else { Step::Arriving };
            spawn_customer(&mut commands, &kit, order, time.elapsed_secs(), step);
            queue.wait = shop.0.next_gap();
        }
    }

    for (entity, mut c, mut t) in &mut customers {
        if let Some((g, e)) = c.gesture {
            let now = e + dt;
            // yumruk tezgâha iner: dükkân sarsılır
            if g == Gesture::Angry && e < SLAM_AT && now >= SLAM_AT {
                look.shake = look.shake.max(match c.order.kind {
                    CustomerKind::Glutton | CustomerKind::RedDemon => 1.0,
                    CustomerKind::Imp | CustomerKind::Skeleton => 0.35,
                    _ => 0.6,
                });
                sfx.play(Cue::PutBack, 0.9, 0.45);
            }
            c.gesture = (now < g.duration()).then_some((g, now));
        }
        // yürüyen müşterinin ağır adımları; uzaktan kısık
        if !matches!(c.step, Step::Waiting | Step::Paying | Step::Queued) {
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
            Step::ToQueue => {
                if walk(&mut t, QUEUE_SPOT, dt) {
                    c.step = Step::Queued;
                    t.rotation = Quat::IDENTITY;
                }
            }
            Step::Queued => {
                c.left -= dt * crate::rules::QUEUE_PATIENCE_RATE;
                if c.left <= 0.0 || !open {
                    c.step = Step::Leaving;
                    if open {
                        // kuyrukta beklemekten bıktı: söylenmeden gider
                        c.act(Gesture::StormOff);
                        shop.0.lose_customer();
                        sfx.play(Cue::Angry(c.order.kind), 0.5, 0.9);
                    }
                }
            }
            Step::Arriving => {
                if walk(&mut t, SERVE_SPOT, dt) {
                    c.step = Step::Waiting;
                    c.act(Gesture::Point);
                    t.rotation = Quat::IDENTITY;
                    let ask = lang.ask(c.order.kind, c.order.wants, shop.0.roll(8));
                    speech.say(
                        lang.customer(c.order.kind),
                        match c.order.extra {
                            Some(x) => lang.and_also(&ask, x),
                            None => ask,
                        },
                        99.0,
                    );
                    sfx.play(Cue::Ask(c.order.kind), 0.8, 1.0);
                }
            }
            Step::Waiting => {
                c.left -= dt;
                if c.left <= 0.0 || !open {
                    c.step = Step::Leaving;
                    // tezgâha bırakılan ilk kalem rafa döner
                    if let Some(g) = c.given.take() {
                        shop.0.put_back(g);
                    }
                    if open {
                        c.act(Gesture::StormOff);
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

/// Yumuşak 0→1→0 zarf: `rise` saniyede çıkar, sona doğru iner.
fn envelope(e: f32, dur: f32, rise: f32) -> f32 {
    let up = (e / rise).clamp(0.0, 1.0);
    let down = ((dur - e) / rise).clamp(0.0, 1.0);
    let s = up.min(down);
    s * s * (3.0 - 2.0 * s)
}

/// `pose` için girdi.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub phase: f32,
    pub moving: bool,
    /// 0 sabırlı, 1 sabrı bitmiş.
    pub rush: f32,
    pub talking: bool,
    pub has_jaw: bool,
    /// Kanatla uçan (imp): hep çırpar.
    pub flyer: bool,
    pub gesture: Option<(Gesture, f32)>,
}

/// Bir eklemin dinlenme pozuna göre o anki dönüşü. Saf fonksiyon, testte sınanır.
///
/// Eksenler glTF'te: +z müşterinin önü (oyuncuya doğru), +y yukarı. Kolda −x
/// dönüşü kolu öne ve yukarı kaldırır; çenede +x ağzı açar; kanatta z ekseni
/// etrafındaki dönüş kanadı çırpar.
pub fn pose(part: Part, a: &Pose) -> Quat {
    let ph = a.phase;
    let g = a.gesture.map(|(g, e)| (g, e, envelope(e, g.duration(), 0.25)));
    match part {
        Part::Head => {
            let (mut roll, mut nod) = if a.moving {
                ((ph * 6.0).sin() * 0.05, (ph * 12.0).sin() * 0.04)
            } else {
                (
                    (ph * (2.0 + a.rush * 10.0)).sin() * 0.05 * (0.4 + a.rush * 2.5),
                    (ph * 1.3).sin() * 0.05,
                )
            };
            if a.talking && !a.has_jaw {
                nod += (ph * 9.0).sin().abs() * 0.09;
            }
            match g {
                Some((Gesture::Happy, e, k)) => nod += (e * 14.0).sin() * 0.18 * k,
                Some((Gesture::Angry | Gesture::StormOff, e, k)) => {
                    roll += (e * 16.0).sin() * 0.14 * k;
                    nod += 0.12 * k;
                }
                _ => {}
            }
            Quat::from_rotation_z(roll) * Quat::from_rotation_x(nod)
        }
        Part::Jaw => {
            let mut open = 0.0;
            if a.talking {
                open = (ph * 13.0).sin().abs() * 0.32;
            }
            if let Some((Gesture::Angry | Gesture::StormOff, e, k)) = g {
                // diş gıcırdatma; iskelet takırdar
                open = f32::max(open, (e * 30.0).sin().abs() * 0.22 * k);
            }
            Quat::from_rotation_x(open)
        }
        Part::ArmL | Part::ArmR => {
            let side = if part == Part::ArmL { 1.0 } else { -1.0 };
            let mut lift = if a.moving {
                (ph * 6.0).sin() * 0.3 * side
            } else {
                (ph * 1.1 + side).sin() * 0.03
            };
            // sabırsız: sağ elin parmakları tezgâhta tıkırdar
            if !a.moving && part == Part::ArmR && a.rush > 0.5 {
                lift -= (ph * 14.0).sin().abs() * 0.1 * (a.rush - 0.5) * 2.0;
            }
            let mut out = 0.0;
            match g {
                Some((Gesture::Point, _, k)) if part == Part::ArmL => {
                    lift -= 0.75 * k;
                    out = 0.45 * k;
                }
                Some((Gesture::Offer, _, k)) if part == Part::ArmR => lift -= 0.55 * k,
                Some((Gesture::Happy, e, k)) => lift -= (1.5 + (e * 12.0).sin() * 0.25) * k,
                Some((Gesture::Angry, e, _)) if part == Part::ArmR => {
                    // kaldır, indir, bir an tezgâhta kal
                    let raise = SLAM_AT - 0.08;
                    lift += if e < raise {
                        -1.3 * (e / raise).min(1.0)
                    } else if e < SLAM_AT {
                        -1.3 + 1.45 * ((e - raise) / 0.08)
                    } else {
                        0.15 * envelope(e - SLAM_AT, Gesture::Angry.duration() - SLAM_AT, 0.2)
                    };
                }
                Some((Gesture::StormOff, e, k)) if part == Part::ArmR => {
                    lift -= (1.6 + (e * 18.0).sin() * 0.25) * k;
                }
                _ => {}
            }
            Quat::from_rotation_x(lift) * Quat::from_rotation_y(out * side)
        }
        Part::WingL | Part::WingR => {
            let side = if part == Part::WingL { -1.0 } else { 1.0 };
            let flap = if a.flyer {
                // imp: hızlı çırpış
                (ph * 18.0).sin() * 0.55
            } else {
                let base = (ph * 1.2).sin() * 0.08 + if a.moving { (ph * 6.0).sin() * 0.15 } else { 0.0 };
                let spread = match g {
                    Some((Gesture::Angry | Gesture::StormOff, _, k)) => 0.45 * k,
                    Some((Gesture::Happy, e, k)) => (e * 10.0).sin() * 0.3 * k,
                    _ => 0.0,
                };
                base + spread
            };
            Quat::from_rotation_z(flap * side)
        }
    }
}

/// Konuşan müşteri: konuşma kutusunda onun adı var ve cümle yeni.
fn talking(speech: &Speech, name: &str) -> bool {
    if speech.line.is_empty() || speech.who != name {
        return false;
    }
    let len = (speech.line.chars().count() as f32 * 0.045).clamp(0.6, 3.5);
    speech.age < len
}

/// Baş, çene, kollar ve kanatlar: yürürken sallanır, beklerken nefes alır,
/// konuşurken ağız oynar, olaylara (`Gesture`) bedenle tepki verir.
pub fn animate(
    time: Res<Time>,
    lang: Res<Lang>,
    speech: Res<Speech>,
    customers: Query<&Customer>,
    thieves: Query<(), With<crate::thief::Thief>>,
    mut joints: Query<(&Joint, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    for (joint, mut tr) in &mut joints {
        let input = if let Ok(c) = customers.get(joint.owner) {
            let kind = c.order.kind;
            Pose {
                phase: t + c.phase,
                moving: !matches!(c.step, Step::Waiting | Step::Paying | Step::Queued),
                rush: 1.0 - (c.left / c.order.patience).clamp(0.0, 1.0),
                talking: talking(&speech, lang.customer(kind)),
                has_jaw: matches!(
                    kind,
                    CustomerKind::RedDemon | CustomerKind::EyeBeast | CustomerKind::Skeleton
                ),
                flyer: kind == CustomerKind::Imp,
                gesture: c.gesture,
            }
        } else if thieves.contains(joint.owner) {
            Pose {
                phase: t * 1.2,
                moving: true,
                flyer: true,
                ..default()
            }
        } else {
            continue;
        };
        let want = joint.rest * pose(joint.part, &input);
        if tr.rotation != want {
            tr.rotation = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn angle(q: Quat) -> f32 {
        q.to_axis_angle().1
    }

    #[test]
    fn gestures_move_the_right_joints() {
        let calm = Pose::default();
        // sakin dururken kollar neredeyse dinlenme pozunda
        assert!(angle(pose(Part::ArmR, &calm)) < 0.05);
        // gösterme sol kolu kaldırır, sağı değil
        let point = Pose { gesture: Some((Gesture::Point, 0.7)), ..calm };
        assert!(angle(pose(Part::ArmL, &point)) > 0.6);
        assert!(angle(pose(Part::ArmR, &point)) < 0.05);
        // memnun: iki kol da havada
        let happy = Pose { gesture: Some((Gesture::Happy, 0.6)), ..calm };
        assert!(angle(pose(Part::ArmL, &happy)) > 1.0 && angle(pose(Part::ArmR, &happy)) > 1.0);
        // kızgın: yumruk önce kalkar, vuruş anında tezgâha iner
        let up = Pose { gesture: Some((Gesture::Angry, 0.3)), ..calm };
        let slam = Pose { gesture: Some((Gesture::Angry, SLAM_AT + 0.01)), ..calm };
        assert!(angle(pose(Part::ArmR, &up)) > 1.0);
        assert!(angle(pose(Part::ArmR, &slam)) < 0.3);
        // hareket bitince zarf sıfır
        let done = Pose { gesture: Some((Gesture::Happy, Gesture::Happy.duration())), ..calm };
        assert!(angle(pose(Part::ArmL, &done)) < 0.05);
    }

    #[test]
    fn talking_opens_the_jaw_or_nods() {
        let mut p = Pose { phase: 0.1, talking: true, has_jaw: true, ..default() };
        assert!(angle(pose(Part::Jaw, &p)) > 0.1);
        let quiet = Pose { talking: false, ..p };
        assert!(angle(pose(Part::Jaw, &quiet)) < 1e-4);
        // çenesi olmayan baş sallar
        p.has_jaw = false;
        let nod = angle(pose(Part::Head, &p));
        let still = angle(pose(Part::Head, &Pose { talking: false, ..p }));
        assert!(nod > still);
    }

    #[test]
    fn imp_wings_flap_mirrored() {
        let at = |ph: f32, part| pose(part, &Pose { phase: ph, flyer: true, ..default() });
        assert!(angle(at(0.05, Part::WingL)) > 0.2 || angle(at(0.12, Part::WingL)) > 0.2);
        // iki kanat ayna: aynı anda zıt yönlere
        assert!((at(0.05, Part::WingL).z + at(0.05, Part::WingR).z).abs() < 1e-4);
    }

    #[test]
    fn talking_follows_the_speech_box() {
        let mut s = Speech::default();
        s.say("İmp", "\"Abi abi abi!\"".into(), 3.0);
        assert!(talking(&s, "İmp"));
        assert!(!talking(&s, "İskelet"));
        s.age = 5.0;
        assert!(!talking(&s, "İmp"));
    }
}
