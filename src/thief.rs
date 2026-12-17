//! Hırsız imp: 2. günden itibaren ara sıra tezgâhtaki yığınlara dadanır.
//! Tıklayıp kovalamazsan birkaç ürün kapıp kaçar.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::lang::Lang;
use crate::player::Aim;
use crate::rules::{CustomerKind, Product};
use crate::sound::{Cue, Sfx};
use crate::world::{Bin, Kit};
use crate::{DayOver, Popup, ShopRes};

const ENTER: Vec3 = Vec3::new(-3.6, 1.7, -3.2);
const ESCAPE: Vec3 = Vec3::new(-4.5, 2.6, -7.0);
const SPEED: f32 = 2.6;
const SCALE: f32 = 0.55;
/// Kaçmadan önce yığının başında oyalandığı süre.
const GRAB_TIME: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Coming,
    Grabbing,
    Fleeing,
}

#[derive(Component)]
pub struct Thief {
    target: Product,
    spot: Vec3,
    step: Step,
    timer: f32,
}

impl Thief {
    /// Nişan küresi (merkez, yarıçap); kaçarken vurulamaz.
    pub fn hitbox(&self, at: Vec3) -> Option<(Vec3, f32)> {
        (self.step != Step::Fleeing).then(|| (at + Vec3::new(0.0, 0.75, 0.16), 0.32))
    }
}

/// Bugünün hırsız planı (kalan süre saniyesi).
#[derive(Resource, Default)]
pub struct Plan {
    pub day: u32,
    pub at: Option<f32>,
}

pub fn run(
    mut commands: Commands,
    time: Res<Time>,
    kit: Res<Kit>,
    lang: Res<Lang>,
    mut plan: ResMut<Plan>,
    mut shop: ResMut<ShopRes>,
    day_over: Res<DayOver>,
    bins: Query<(&Bin, &GlobalTransform)>,
    mut thieves: Query<(Entity, &mut Thief, &mut Transform)>,
    mut popup: ResMut<Popup>,
    mut sfx: ResMut<Sfx>,
    shot: Res<crate::Shot>,
    story: Res<crate::story::Story>,
) {
    if plan.day != shop.0.day {
        plan.day = shop.0.day;
        plan.at = if shot.active() {
            None
        } else {
            shop.0.thief_at()
        };
        return;
    }
    let open = shop.0.open() && day_over.0.is_none() && !story.telling();
    if open && plan.at.is_some_and(|at| shop.0.time_left <= at) {
        plan.at = None;
        // tezgâhtaki (oyuncunun önündeki) dolu yığınlardan biri
        let full: Vec<(Product, Vec3)> = bins
            .iter()
            .filter(|(b, t)| t.translation().z < 0.0 && shop.0.stock[b.0.index()] > 0)
            .map(|(b, t)| (b.0, t.translation()))
            .collect();
        if !full.is_empty() {
            let (target, at) = full[shop.0.roll(full.len())];
            let spot = Vec3::new(at.x, 0.62, at.z - 0.42);
            commands.spawn((
                Thief {
                    target,
                    spot,
                    step: Step::Coming,
                    timer: 0.0,
                },
                WorldAssetRoot(kit.customer(CustomerKind::Imp)),
                Transform::from_translation(ENTER).with_scale(Vec3::splat(SCALE)),
            ));
        }
    }
    let dt = time.delta_secs();
    for (e, mut th, mut t) in &mut thieves {
        th.timer += dt;
        let bob = (th.timer * 9.0).sin() * 0.04;
        match th.step {
            Step::Coming => {
                if fly(&mut t, th.spot, dt) {
                    th.step = Step::Grabbing;
                    th.timer = 0.0;
                    popup.show(lang.thief_alert().to_string());
                    sfx.play(Cue::Ask(CustomerKind::Imp), 0.9, 1.35);
                }
            }
            Step::Grabbing => {
                t.translation = th.spot + Vec3::Y * bob;
                if th.timer >= GRAB_TIME || !open {
                    let n = if open { shop.0.steal(th.target) } else { 0 };
                    if n > 0 {
                        popup.show(lang.stolen(n, th.target));
                        sfx.play(Cue::Happy(CustomerKind::Imp), 0.9, 1.4);
                    }
                    th.step = Step::Fleeing;
                }
            }
            Step::Fleeing => {
                if fly(&mut t, ESCAPE, dt * 1.4) {
                    commands.entity(e).despawn();
                }
            }
        }
    }
}

/// Sol tık nişangâhtaki hırsıza: eli boş kaçar.
pub fn shoo(
    mouse: Res<ButtonInput<MouseButton>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    aim: Res<Aim>,
    lang: Res<Lang>,
    mut thieves: Query<&mut Thief>,
    mut popup: ResMut<Popup>,
    mut sfx: ResMut<Sfx>,
) {
    let grabbed = cursor
        .single()
        .is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if !grabbed || !mouse.just_pressed(MouseButton::Left) {
        return;
    }
    if let Aim::Thief(e) = *aim
        && let Ok(mut th) = thieves.get_mut(e)
        && th.step != Step::Fleeing
    {
        th.step = Step::Fleeing;
        popup.show(lang.shooed().to_string());
        sfx.play(Cue::Angry(CustomerKind::Imp), 0.9, 1.4);
        sfx.play(Cue::PutBack, 0.7, 0.7);
    }
}

/// Hedefe uçar, oraya bakar; varınca `true`.
fn fly(t: &mut Transform, to: Vec3, dt: f32) -> bool {
    let d = to - t.translation;
    let step = SPEED * dt;
    if d.length() <= step {
        t.translation = to;
        t.rotation = Quat::IDENTITY;
        return true;
    }
    let dir = d.normalize();
    t.translation += dir * step;
    let flat = Vec3::new(dir.x, 0.0, dir.z);
    if flat.length_squared() > 1e-4 {
        t.rotation = Transform::IDENTITY
            .looking_to(-flat.normalize(), Vec3::Y)
            .rotation;
    }
    false
}
