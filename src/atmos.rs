//! Atmosfer: havada kıvılcım ve kül, Kızıl Ay günlerinde kan yağmuru ve
//! kızıla dönen sis/ışık, gerilim anlarında daralan vinyet.
//!
//! Hepsi oyun dünyasına aittir (DESIGN.md: arayüz MOTION 1, dünya serbest).
//! Parçacıklar küçük, ışıksız (unlit) kutulardır; PS2 tuvalinde birkaç piksel.

use bevy::light::GlobalAmbientLight;
use bevy::prelude::*;

use crate::ps2::Ps2Fx;
use crate::world::MainCamera;
use crate::{DayOver, ShopRes};

const EMBERS: usize = 95;
const ASH: usize = 50;
const DROPS: usize = 320;

/// Kıvılcımlar mağaranın lav tarafından yükselir.
const EMBER_BOX: (Vec3, Vec3) = (Vec3::new(-5.0, 0.0, -9.0), Vec3::new(5.0, 0.5, -1.6));
/// Kül tezgâh önünde ve kulübe çevresinde süzülür.
const ASH_BOX: (Vec3, Vec3) = (Vec3::new(-3.5, 0.0, -6.0), Vec3::new(3.5, 3.2, 1.6));
/// Kan yağmuru tezgâhın önüne yağar (kulübenin içine değil).
const RAIN_BOX: (Vec3, Vec3) = (Vec3::new(-4.5, 0.0, -9.0), Vec3::new(4.5, 5.0, -1.35));

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Ember,
    Ash,
    Drop,
}

#[derive(Component)]
pub struct Mote {
    kind: Kind,
    seed: f32,
    vel: Vec3,
}

/// Normal ve Kızıl Ay değerleri; ikisinin arasında yumuşak geçilir.
#[derive(Resource)]
pub struct Weather {
    /// 0 normal, 1 Kızıl Ay.
    pub moon: f32,
    /// 0..1 gerilim (son saniyeler, hırsız).
    pub tension: f32,
}

/// Küçük, durumsuz karıştırıcı: aynı tohum aynı sayı.
fn hash(n: f32) -> f32 {
    ((n * 12.9898).sin() * 43_758.547).fract().abs()
}

fn in_box(b: (Vec3, Vec3), seed: f32) -> Vec3 {
    Vec3::new(
        b.0.x + (b.1.x - b.0.x) * hash(seed),
        b.0.y + (b.1.y - b.0.y) * hash(seed + 1.7),
        b.0.z + (b.1.z - b.0.z) * hash(seed + 3.1),
    )
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.insert_resource(Weather { moon: 0.0, tension: 0.0 });
    let unlit = |c: Color| StandardMaterial {
        base_color: c,
        unlit: true,
        ..default()
    };
    let ember_mesh = meshes.add(Cuboid::new(0.065, 0.065, 0.065));
    let ash_mesh = meshes.add(Cuboid::new(0.04, 0.008, 0.04));
    let drop_mesh = meshes.add(Cuboid::new(0.022, 0.45, 0.022));
    let ember_mats = [
        // lavın önünde seçilsin diye sarıya, akkora çalan parlak tonlar
        materials.add(unlit(Color::srgb(1.0, 0.85, 0.4))),
        materials.add(unlit(Color::srgb(1.0, 0.68, 0.2))),
        materials.add(unlit(Color::srgb(1.0, 0.95, 0.65))),
    ];
    let ash_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.32, 0.3),
        perceptual_roughness: 1.0,
        ..default()
    });
    let drop_mat = materials.add(unlit(Color::srgb(0.62, 0.04, 0.03)));

    for i in 0..EMBERS {
        let seed = i as f32 * 7.13;
        let mut at = in_box(EMBER_BOX, seed);
        at.y = 4.0 * hash(seed + 9.0);
        commands.spawn((
            Mote {
                kind: Kind::Ember,
                seed,
                vel: Vec3::new(0.0, 0.35 + 0.5 * hash(seed + 5.0), 0.0),
            },
            Mesh3d(ember_mesh.clone()),
            MeshMaterial3d(ember_mats[i % ember_mats.len()].clone()),
            Transform::from_translation(at),
            bevy::light::NotShadowCaster,
        ));
    }
    for i in 0..ASH {
        let seed = 500.0 + i as f32 * 3.37;
        commands.spawn((
            Mote {
                kind: Kind::Ash,
                seed,
                vel: Vec3::new(0.0, -(0.08 + 0.12 * hash(seed + 5.0)), 0.0),
            },
            Mesh3d(ash_mesh.clone()),
            MeshMaterial3d(ash_mat.clone()),
            Transform::from_translation(in_box(ASH_BOX, seed)),
            bevy::light::NotShadowCaster,
        ));
    }
    for i in 0..DROPS {
        let seed = 1000.0 + i as f32 * 1.91;
        commands.spawn((
            Mote {
                kind: Kind::Drop,
                seed,
                vel: Vec3::new(0.25, -(7.0 + 3.0 * hash(seed + 5.0)), 0.0),
            },
            Mesh3d(drop_mesh.clone()),
            MeshMaterial3d(drop_mat.clone()),
            Transform::from_translation(in_box(RAIN_BOX, seed)),
            Visibility::Hidden,
            bevy::light::NotShadowCaster,
        ));
    }
}

/// Parçacıklar: kıvılcım yükselir ve salınır, kül süzülür, kan damlası düşer.
/// Kutudan çıkan parçacık karşı uçtan yeniden girer.
pub fn motes(
    time: Res<Time>,
    weather: Res<Weather>,
    mut motes: Query<(&mut Mote, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs().min(0.1);
    let t = time.elapsed_secs();
    let raining = weather.moon > 0.5;
    for (mut m, mut tr, mut vis) in &mut motes {
        let s = m.seed;
        match m.kind {
            Kind::Ember => {
                let sway = Vec3::new((t * 1.3 + s).sin(), 0.0, (t * 0.9 + s * 2.0).cos()) * 0.25;
                tr.translation += (m.vel + sway) * dt;
                // yükseldikçe söner: küçülür
                let life = 1.0 - (tr.translation.y / 4.5).clamp(0.0, 1.0);
                tr.scale = Vec3::splat(0.4 + 0.6 * life);
                if tr.translation.y > 4.5 {
                    m.seed += 0.618;
                    tr.translation = in_box(EMBER_BOX, m.seed);
                }
            }
            Kind::Ash => {
                let drift = Vec3::new((t * 0.6 + s).sin() * 0.12, 0.0, (t * 0.4 + s).cos() * 0.08);
                tr.translation += (m.vel + drift) * dt;
                tr.rotation = Quat::from_rotation_y(t * 0.7 + s) * Quat::from_rotation_x((t + s).sin() * 0.6);
                if tr.translation.y < 0.0 {
                    m.seed += 0.618;
                    tr.translation = in_box(ASH_BOX, m.seed);
                    tr.translation.y = ASH_BOX.1.y;
                }
            }
            Kind::Drop => {
                let want = if raining { Visibility::Inherited } else { Visibility::Hidden };
                if *vis != want {
                    *vis = want;
                }
                if !raining {
                    continue;
                }
                tr.translation += m.vel * dt;
                if tr.translation.y < 0.0 {
                    m.seed += 0.618;
                    tr.translation = in_box(RAIN_BOX, m.seed);
                    tr.translation.y = RAIN_BOX.1.y;
                }
            }
        }
    }
}

const FOG: Color = Color::srgb(0.32, 0.11, 0.05);
const FOG_MOON: Color = Color::srgb(0.36, 0.03, 0.03);
const AMBIENT: Color = Color::srgb(1.0, 0.62, 0.42);
const AMBIENT_MOON: Color = Color::srgb(1.0, 0.32, 0.28);

fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_linear(), b.to_linear());
    Color::LinearRgba(LinearRgba::new(
        a.red + (b.red - a.red) * t,
        a.green + (b.green - a.green) * t,
        a.blue + (b.blue - a.blue) * t,
        1.0,
    ))
}

/// Kızıl Ay ve gerilim hedeflerine yumuşak geçiş; sis, ortam ışığı ve son işlem.
pub fn weather(
    time: Res<Time>,
    shop: Res<ShopRes>,
    day_over: Res<DayOver>,
    thieves: Query<(), With<crate::thief::Thief>>,
    mut weather: ResMut<Weather>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut fogs: Query<&mut DistanceFog, With<MainCamera>>,
    mut fxs: Query<&mut Ps2Fx>,
) {
    let dt = time.delta_secs().min(0.1);
    let moon = if shop.0.blood_moon { 1.0 } else { 0.0 };
    let open = shop.0.open() && day_over.0.is_none();
    let tension: f32 = if !open {
        0.0
    } else if !thieves.is_empty() {
        0.8
    } else if shop.0.time_left <= 20.0 {
        0.3 + 0.5 * (1.0 - shop.0.time_left / 20.0)
    } else {
        0.0
    };
    weather.moon += (moon - weather.moon) * (dt * 0.8).min(1.0);
    weather.tension += (tension - weather.tension) * (dt * 2.0).min(1.0);
    let m = weather.moon;
    ambient.color = mix(AMBIENT, AMBIENT_MOON, m);
    for mut fog in &mut fogs {
        fog.color = mix(FOG, FOG_MOON, m);
    }
    // Kızıl Ay hafif kan yıkaması; gerilimde vinyet daralır
    let flash = 0.1 * m;
    let tunnel = (0.25 * m).max(0.55 * weather.tension);
    for mut fx in &mut fxs {
        if (fx.flash - flash).abs() > 0.002 || (fx.tunnel - tunnel).abs() > 0.002 {
            fx.flash = flash;
            fx.tunnel = tunnel;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_points_stay_in_their_boxes() {
        for b in [EMBER_BOX, ASH_BOX, RAIN_BOX] {
            for i in 0..500 {
                let p = in_box(b, i as f32 * 0.618);
                assert!(p.cmpge(b.0).all() && p.cmple(b.1).all(), "{p} kutu dışında");
            }
        }
        // yağmur kulübeye girmez
        assert!(RAIN_BOX.1.z < crate::world::EYE.z - 1.5);
    }
}
