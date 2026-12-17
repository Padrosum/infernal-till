//! Sahne: Blender'da üretilen kulübe ve mağara (`blender/shop.py`), ışıklar
//! ve kamera. Raftaki ürünler, eller ve müşteriler de glTF'ten gelir.

use bevy::camera::Exposure;
use bevy::light::GlobalAmbientLight;
use bevy::prelude::*;

use crate::ps2::{camera_bundle, Canvas};
use crate::rules::{CustomerKind, Flaw, Product};

/// Oyuncunun göz noktası.
pub const EYE: Vec3 = Vec3::new(0.0, 1.66, 0.7);
/// Müşterinin tezgâh önünde durduğu yer.
pub const SERVE_SPOT: Vec3 = Vec3::new(0.0, 0.0, -1.75);
/// Eldeki ürünün kamera içindeki yeri (taban noktası); eller buna göre modellendi.
pub const HOLD: Vec3 = Vec3::new(0.08, -0.31, -0.45);

/// Arka duvar rafının üst yüzü (y) ve derinlik ortası (z); `blender/shop.py` ile aynı.
const BACK_SHELF: Vec3 = Vec3::new(0.0, 1.08, 1.12);

#[derive(Component)]
pub struct MainCamera;

/// Kameraya bağlı eller; yalnız bir şey tutarken görünür.
#[derive(Component)]
pub struct Hands;

/// Raftaki ürün yığını: üstüne nişan alınıp tıklanınca eline bir tane gelir.
#[derive(Component)]
pub struct Bin(pub Product);

/// Yığındaki tek bir ürün modeli; stok azaldıkça sırayla gizlenir.
#[derive(Component)]
pub struct BinCopy(pub usize);

#[derive(Component)]
pub struct Flicker {
    pub base: f32,
    pub phase: f32,
}

/// glTF sahneleri.
#[derive(Resource)]
pub struct Kit {
    products: [Handle<WorldAsset>; 6],
    customers: [Handle<WorldAsset>; 7],
    /// Ruh küreleri: gerçek, yeşil, çatlak, damgalı.
    orbs: [Handle<WorldAsset>; 4],
}

impl Kit {
    pub fn product(&self, p: Product) -> Handle<WorldAsset> {
        self.products[p.index()].clone()
    }

    pub fn customer(&self, k: CustomerKind) -> Handle<WorldAsset> {
        self.customers[k.index()].clone()
    }

    /// Kusura göre küre modeli (titreme gerçek modelle, kodla yapılır).
    pub fn orb(&self, fake: Option<Flaw>) -> Handle<WorldAsset> {
        let i = match fake {
            None | Some(Flaw::Flicker) => 0,
            Some(Flaw::Color) => 1,
            Some(Flaw::Crack) => 2,
            Some(Flaw::Stamp) => 3,
        };
        self.orbs[i].clone()
    }
}

fn scene(assets: &AssetServer, file: &'static str) -> Handle<WorldAsset> {
    assets.load(GltfAssetLabel::Scene(0).from_asset(file))
}

fn point(color: Color, intensity: f32, range: f32, radius: f32) -> PointLight {
    PointLight { color, intensity, range, radius, shadow_maps_enabled: false, ..default() }
}

pub fn spawn_world(mut commands: Commands, assets: Res<AssetServer>, canvas: Res<Canvas>) {
    let kit = Kit {
        products: [
            scene(&assets, "models/soul_jar.glb"),
            scene(&assets, "models/lava_potion.glb"),
            scene(&assets, "models/cursed_skull.glb"),
            scene(&assets, "models/matches.glb"),
            scene(&assets, "models/scroll.glb"),
            scene(&assets, "models/pepper.glb"),
        ],
        customers: [
            scene(&assets, "models/red_demon.glb"),
            scene(&assets, "models/eye_beast.glb"),
            scene(&assets, "models/hooded.glb"),
            scene(&assets, "models/imp.glb"),
            scene(&assets, "models/accountant.glb"),
            scene(&assets, "models/skeleton.glb"),
            scene(&assets, "models/glutton.glb"),
        ],
        orbs: [
            scene(&assets, "models/soul_orb.glb"),
            scene(&assets, "models/soul_orb_green.glb"),
            scene(&assets, "models/soul_orb_cracked.glb"),
            scene(&assets, "models/soul_orb_stamped.glb"),
        ],
    };
    commands.spawn(WorldAssetRoot(scene(&assets, "models/shop.glb")));
    commands.spawn(WorldAssetRoot(scene(&assets, "models/cave.glb")));

    // tezgâhın solunda ürün yığınları (tabelanın altında)
    // tezgâhın solunda üç yığın, arkadaki duvar rafında üç yığın (arkanı dön)
    let bins = [
        (Product::SoulJar, Vec3::new(-1.3, 1.02, -0.66)),
        (Product::LavaPotion, Vec3::new(-0.92, 1.02, -0.62)),
        (Product::CursedSkull, Vec3::new(-0.56, 1.02, -0.66)),
        (Product::BrimstoneMatches, Vec3::new(-0.7, BACK_SHELF.y, BACK_SHELF.z)),
        (Product::CurseScroll, Vec3::new(0.0, BACK_SHELF.y, BACK_SHELF.z)),
        (Product::DevilPepper, Vec3::new(0.7, BACK_SHELF.y, BACK_SHELF.z)),
    ];
    for (product, at) in bins {
        let bin = commands.spawn((Bin(product), Transform::from_translation(at), Visibility::default())).id();
        for (i, off) in [Vec3::new(-0.08, 0.0, 0.06), Vec3::new(0.08, 0.0, 0.04), Vec3::new(0.0, 0.0, -0.1)].into_iter().enumerate() {
            commands.spawn((
                BinCopy(i),
                WorldAssetRoot(kit.product(product)),
                Transform::from_translation(off).with_rotation(Quat::from_rotation_y(i as f32 * 1.3 - 0.3)),
                ChildOf(bin),
            ));
        }
    }

    // --- ışık: lavın sıcak turuncusu her yere vurur, meşaleler yolu işaretler
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(1.0, 0.62, 0.42), brightness: 380.0, ..default() });
    commands.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.55, 0.3), illuminance: 900.0, shadow_maps_enabled: false, ..default() },
        Transform::from_xyz(-6.0, 3.0, -4.0).looking_at(Vec3::new(0.0, 1.0, -1.0), Vec3::Y),
    ));
    let torches = [Vec3::new(-2.6, 2.0, -5.5), Vec3::new(2.8, 2.0, -6.5), Vec3::new(-1.8, 2.0, -12.0), Vec3::new(2.6, 2.0, -13.0), Vec3::new(-2.2, 2.0, -19.0)];
    for (i, at) in torches.into_iter().enumerate() {
        commands.spawn((point(Color::srgb(1.0, 0.6, 0.3), 90_000.0, 10.0, 0.1), Flicker { base: 90_000.0, phase: i as f32 * 1.7 }, Transform::from_translation(at)));
    }
    for (at, power, range) in [
        (Vec3::new(-5.0, 1.2, -5.5), 400_000.0, 14.0),
        (Vec3::new(-7.0, 1.0, -12.0), 400_000.0, 16.0),
        (Vec3::new(0.8, 2.0, -21.5), 500_000.0, 18.0),
        (Vec3::new(6.5, 2.0, -17.0), 250_000.0, 12.0),
    ] {
        commands.spawn((point(Color::srgb(1.0, 0.42, 0.12), power, range, 0.5), Flicker { base: power, phase: at.x }, Transform::from_translation(at)));
    }
    // müşterinin yüzünü aydınlatan tezgâh lambası
    commands.spawn((point(Color::srgb(1.0, 0.72, 0.45), 70_000.0, 6.0, 0.05), Flicker { base: 70_000.0, phase: 0.4 }, Transform::from_xyz(0.0, 2.6, -0.4)));

    // --- kamera ve eller
    let camera = commands
        .spawn((
            Camera3d::default(),
            camera_bundle(&canvas),
            Projection::Perspective(PerspectiveProjection { fov: 70f32.to_radians(), near: 0.05, ..default() }),
            Exposure::BLENDER,
            DistanceFog {
                color: Color::srgb(0.32, 0.11, 0.05),
                directional_light_color: Color::NONE,
                directional_light_exponent: 8.0,
                falloff: FogFalloff::Linear { start: 9.0, end: 34.0 },
            },
            Transform::from_translation(EYE),
            MainCamera,
        ))
        .id();
    commands.spawn((Hands, WorldAssetRoot(scene(&assets, "models/hands.glb")), Transform::default(), Visibility::Hidden, ChildOf(camera)));
    commands.insert_resource(kit);
}

/// Meşale ve lav titremesi.
pub fn animate(time: Res<Time>, mut lights: Query<(&mut PointLight, &Flicker)>) {
    let t = time.elapsed_secs();
    for (mut light, f) in &mut lights {
        let wobble = (t * 9.0 + f.phase).sin() * 0.08 + (t * 23.0 + f.phase * 3.0).sin() * 0.05;
        light.intensity = f.base * (1.0 + wobble);
    }
}

/// Kameraya bağlı eller ve eldeki ürün gölge düşürmesin: tezgâh lambası onları
/// arka duvara dev bir leke olarak yansıtıyordu.
pub fn no_view_shadows(
    mut commands: Commands,
    meshes: Query<Entity, (Added<Mesh3d>, Without<bevy::light::NotShadowCaster>)>,
    parents: Query<&ChildOf>,
    camera: Query<Entity, With<MainCamera>>,
) {
    let Ok(camera) = camera.single() else { return };
    for e in &meshes {
        if parents.iter_ancestors(e).any(|a| a == camera) {
            commands.entity(e).insert(bevy::light::NotShadowCaster);
        }
    }
}

/// Yığında stok kadar model görünür (en çok üç).
pub fn show_stock(shop: Res<crate::ShopRes>, bins: Query<&Bin>, mut copies: Query<(&BinCopy, &ChildOf, &mut Visibility)>) {
    if !shop.is_changed() {
        return;
    }
    for (copy, parent, mut vis) in &mut copies {
        let Ok(bin) = bins.get(parent.parent()) else { continue };
        let want = if (copy.0 as u32) < shop.0.stock[bin.0.index()] { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
}
