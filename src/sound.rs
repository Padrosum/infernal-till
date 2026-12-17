//! Ses: döngülü lav ambiyansı ve olay sesleri. Sesler `tools/sfx.py` ile
//! üretilir. `INFERNAL_MUTE=1` ve çekim modu hepsini keser.
//!
//! Oyun kodu sesi `Sfx::play` ile kuyruğa atar; tek bir sistem çalar.

use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
use bevy::prelude::*;

use crate::rules::CustomerKind;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cue {
    Step,
    CustomerStep,
    Pickup,
    PutBack,
    Sale,
    Wrong,
    Tick,
    DayEnd,
    Ask(CustomerKind),
    Happy(CustomerKind),
    Angry(CustomerKind),
}

#[derive(Resource)]
pub struct Sfx {
    muted: bool,
    queue: Vec<(Cue, f32, f32)>,
    steps: Vec<Handle<AudioSource>>,
    customer_steps: Vec<Handle<AudioSource>>,
    pickup: Handle<AudioSource>,
    putback: Handle<AudioSource>,
    sale: Handle<AudioSource>,
    wrong: Handle<AudioSource>,
    tick: Handle<AudioSource>,
    day_end: Handle<AudioSource>,
    /// [tip][ask, happy, angry]
    voices: [[Handle<AudioSource>; 3]; 7],
    turn: usize,
}

impl Sfx {
    /// Testler için: ses dosyası yüklemeyen, sessiz kuyruk.
    #[cfg(test)]
    pub fn silent() -> Self {
        Sfx {
            muted: true,
            queue: Vec::new(),
            steps: Vec::new(),
            customer_steps: Vec::new(),
            pickup: default(),
            putback: default(),
            sale: default(),
            wrong: default(),
            tick: default(),
            day_end: default(),
            voices: std::array::from_fn(|_| std::array::from_fn(|_| default())),
            turn: 0,
        }
    }

    /// Sesi kuyruğa atar. `volume` 0..1, `speed` perde/hız çarpanı.
    pub fn play(&mut self, cue: Cue, volume: f32, speed: f32) {
        if !self.muted && volume > 0.01 {
            self.queue.push((cue, volume, speed));
        }
    }

    fn handle(&mut self, cue: Cue) -> Handle<AudioSource> {
        self.turn = self.turn.wrapping_add(1);
        let kind = |k: CustomerKind| k.index();
        match cue {
            Cue::Step => self.steps[self.turn % self.steps.len()].clone(),
            Cue::CustomerStep => self.customer_steps[self.turn % self.customer_steps.len()].clone(),
            Cue::Pickup => self.pickup.clone(),
            Cue::PutBack => self.putback.clone(),
            Cue::Sale => self.sale.clone(),
            Cue::Wrong => self.wrong.clone(),
            Cue::Tick => self.tick.clone(),
            Cue::DayEnd => self.day_end.clone(),
            Cue::Ask(k) => self.voices[kind(k)][0].clone(),
            Cue::Happy(k) => self.voices[kind(k)][1].clone(),
            Cue::Angry(k) => self.voices[kind(k)][2].clone(),
        }
    }
}

pub fn setup(mut commands: Commands, assets: Res<AssetServer>, shot: Res<crate::Shot>) {
    let muted = shot.active() || std::env::var("INFERNAL_MUTE").ok().as_deref() == Some("1");
    let load = |name: &str| assets.load::<AudioSource>(format!("sfx/{name}.wav"));
    let voice = |p: &str| [load(&format!("{p}_ask")), load(&format!("{p}_happy")), load(&format!("{p}_angry"))];
    let sfx = Sfx {
        muted,
        queue: Vec::new(),
        steps: (0..4).map(|k| load(&format!("step{k}"))).collect(),
        customer_steps: (0..2).map(|k| load(&format!("cstep{k}"))).collect(),
        pickup: load("pickup"),
        putback: load("putback"),
        sale: load("sale"),
        wrong: load("wrong"),
        tick: load("tick"),
        day_end: load("day_end"),
        voices: [voice("red"), voice("eye"), voice("hood"), voice("imp"), voice("acct"), voice("skel"), voice("glut")],
        turn: 0,
    };
    if !muted {
        commands.spawn((AudioPlayer::new(load("ambience")), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.55))));
    }
    commands.insert_resource(sfx);
}

pub fn play(mut commands: Commands, mut sfx: ResMut<Sfx>) {
    let queued = std::mem::take(&mut sfx.queue);
    for (cue, volume, speed) in queued {
        let handle = sfx.handle(cue);
        commands.spawn((
            AudioPlayer::new(handle),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)).with_speed(speed),
        ));
    }
}
