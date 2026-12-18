//! Küreyle ödeme: müşteri tezgâha bir ruh küresi bırakır. F ile yakından
//! bakarsın; sahtenin bir kusuru vardır (yeşil ışık, çatlak, "LİMBO"
//! damgası ya da titreyen ışık). E kabul, Q red.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::customer::{Customer, Pending, Step};
use crate::lang::Lang;
use crate::rules::{BOUNTY, Flaw, Sale};
use crate::sound::{Cue, Sfx};
use crate::world::{Kit, MainCamera};
use crate::{Popup, ShopRes, Speech};

/// Kürenin tezgâhtaki yeri: oyuncunun hemen önü.
const ORB_SPOT: Vec3 = Vec3::new(0.12, 1.02, -0.5);
/// Muayenede kamera önündeki yeri.
const INSPECT: Vec3 = Vec3::new(0.0, -0.1, -0.32);

#[derive(Component)]
pub struct Orb {
    flicker: bool,
    pub inspecting: bool,
    spin: f32,
}

/// Satış onaylandı ama ödeme küreyle: küreyi tezgâha koy, müşteriyi beklet.
/// `inspect_on` verilirse küre doğrudan o kameranın önünde, muayenede açılır.
pub fn place(
    commands: &mut Commands,
    kit: &Kit,
    c: &mut Customer,
    sale: Sale,
    fake: Option<Flaw>,
    inspect_on: Option<Entity>,
) {
    let orb = commands
        .spawn((
            Orb {
                flicker: fake == Some(Flaw::Flicker),
                inspecting: inspect_on.is_some(),
                spin: 0.0,
            },
            WorldAssetRoot(kit.orb(fake)),
            match inspect_on {
                Some(_) => Transform::from_translation(INSPECT).with_scale(Vec3::splat(1.05)),
                None => Transform::from_translation(ORB_SPOT),
            },
            Visibility::default(),
        ))
        .id();
    if let Some(cam) = inspect_on {
        commands.entity(orb).insert(ChildOf(cam));
    }
    c.pending = Some(Pending { sale, fake, orb });
    c.step = Step::Paying;
}

/// F / E / Q tuşları.
pub fn decide(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    cursor: Query<&CursorOptions, With<PrimaryWindow>>,
    camera: Query<Entity, With<MainCamera>>,
    lang: Res<Lang>,
    mut customers: Query<&mut Customer>,
    mut orbs: Query<(&mut Orb, &mut Transform)>,
    mut shop: ResMut<ShopRes>,
    mut speech: ResMut<Speech>,
    mut popup: ResMut<Popup>,
    mut sfx: ResMut<Sfx>,
) {
    let grabbed = cursor
        .single()
        .is_ok_and(|c| c.grab_mode != CursorGrabMode::None);
    if !grabbed {
        return;
    }
    let Some(mut c) = customers.iter_mut().find(|c| c.step == Step::Paying) else {
        return;
    };
    let Some(p) = c.pending else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyF)
        && let Ok((mut orb, mut t)) = orbs.get_mut(p.orb)
    {
        orb.inspecting = !orb.inspecting;
        if orb.inspecting && shop.0.has(crate::rules::Upgrade::Magnifier) {
            popup.show(lang.magnifier(p.fake));
        }
        if orb.inspecting {
            if let Ok(cam) = camera.single() {
                commands.entity(p.orb).insert(ChildOf(cam));
            }
            *t = Transform::from_translation(INSPECT).with_scale(Vec3::splat(1.05));
        } else {
            commands.entity(p.orb).remove::<ChildOf>();
            *t = Transform::from_translation(ORB_SPOT);
        }
        sfx.play(Cue::Tick, 0.5, 1.6);
        return;
    }
    let accept = keys.just_pressed(KeyCode::KeyE);
    let refuse = keys.just_pressed(KeyCode::KeyQ);
    if !accept && !refuse {
        return;
    }
    let kind = c.order.kind;
    let who = lang.customer(kind);
    let roll = shop.0.roll(8);
    if accept {
        shop.0.credit(p.sale, p.fake.is_some());
        match crate::story::rumor(*lang, kind, shop.0.day, shop.0.roll(100)) {
            Some(gossip) => speech.say(who, gossip, 5.5),
            None => speech.say(who, lang.thanks(kind, c.order.wants, roll), 3.5),
        }
        popup.show(lang.sold(p.sale.price, p.sale.tip));
        sfx.play(Cue::Sale, 0.8, 1.0);
        sfx.play(Cue::Happy(kind), 0.75, 1.0);
        c.act(crate::customer::Gesture::Happy);
    } else {
        // müşteri ürünü bırakıp gider: rafa geri döner
        shop.0.put_back(c.order.wants);
        if let Some(x) = c.order.extra {
            shop.0.put_back(x);
        }
        let fake = p.fake.is_some();
        speech.say(who, lang.rejected(kind, fake, roll), 3.5);
        if fake {
            shop.0.catch_fake();
            popup.show(lang.bounty(BOUNTY));
            sfx.play(Cue::Sale, 0.7, 1.3);
            sfx.play(Cue::Angry(kind), 0.8, 1.2);
            c.act(crate::customer::Gesture::StormOff);
        } else {
            shop.0.lose_customer();
            sfx.play(Cue::Wrong, 0.6, 0.9);
            sfx.play(Cue::Angry(kind), 0.9, 0.9);
            c.act(crate::customer::Gesture::StormOff);
        }
    }
    commands.entity(p.orb).despawn();
    c.pending = None;
    c.step = Step::Leaving;
}

/// Kürenin içi döner; muayenede yavaşça çevrilir; titreyen sahte göz kırpar.
pub fn animate(time: Res<Time>, mut orbs: Query<(&mut Orb, &mut Transform, &mut Visibility)>) {
    let t = time.elapsed_secs();
    for (mut orb, mut tr, mut vis) in &mut orbs {
        orb.spin += time.delta_secs() * if orb.inspecting { 0.9 } else { 0.3 };
        // yüz oyuncuya dönük kalsın diye yalnız hafifçe salınır
        tr.rotation = Quat::from_rotation_y(orb.spin.sin() * 0.6);
        if orb.flicker {
            let on = (t * 23.0).sin() + (t * 7.3).sin() * 0.8 > -0.9;
            let want = if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
            if *vis != want {
                *vis = want;
            }
        }
    }
}
