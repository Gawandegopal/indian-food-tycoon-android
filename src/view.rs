//! Procedural diorama art: detailed low-poly models, realistic materials and lighting,
//! plus hand-animated life everywhere (walk cycles, cooking fire, traffic, birds, lamps).
use crate::{economy::SaveData, game::*};
use bevy::{
    color::LinearRgba,
    core_pipeline::tonemapping::Tonemapping,
    pbr::{CascadeShadowConfigBuilder, DirectionalLightShadowMap},
    prelude::*,
    render::{camera::ScalingMode, mesh::VertexAttributeValues},
};
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CAM_OFFSET: Vec3 = Vec3::new(9.2, 13.5, 15.2);
const CAM_LOOK: Vec3 = Vec3::new(0.0, 0.2, 2.6);
const TRAY_POS: Vec3 = Vec3::new(0.0, 0.97, 0.64);
const PANTRY_POS: (f32, f32) = (PANTRY.x, PANTRY.y);
const PLANTS: [(f32, f32); 6] = [(-7.85, -4.8), (7.85, -4.8), (-7.9, 2.4), (7.9, 2.4), (-3.6, 8.02), (3.6, 8.02)];

/// Graphics quality switch (pause menu / G key). Off = "Fast": no shadows, no MSAA, fewer effects.
#[derive(Resource)]
pub struct Realistic(pub bool);
impl Default for Realistic {
    fn default() -> Self {
        Self(true)
    }
}

// ---------------------------------------------------------------------------------------------
// Materials & meshes
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Finish {
    Matte,
    Cloth,
    Skin,
    Metal,
    Gold,
    Gloss,
    Glass,
    Glow,
    Ember,
    Leaf,
    Smoke,
    Steam,
}

impl Finish {
    fn material(self, color: u32) -> StandardMaterial {
        let (r, g, b) = ((color >> 16) as u8, (color >> 8) as u8, color as u8);
        let base = Color::srgb_u8(r, g, b);
        let lin = base.to_linear();
        let mut m = StandardMaterial { base_color: base, ..default() };
        match self {
            Finish::Matte => {
                m.perceptual_roughness = 0.93;
                m.reflectance = 0.22;
            }
            Finish::Cloth => {
                m.perceptual_roughness = 0.98;
                m.reflectance = 0.1;
            }
            Finish::Skin => {
                m.perceptual_roughness = 0.58;
                m.reflectance = 0.38;
            }
            Finish::Metal => {
                m.perceptual_roughness = 0.28;
                m.metallic = 0.88;
                m.reflectance = 0.82;
            }
            Finish::Gold => {
                m.perceptual_roughness = 0.24;
                m.metallic = 0.95;
                m.reflectance = 0.9;
                m.emissive = LinearRgba::rgb(lin.red * 0.08, lin.green * 0.06, lin.blue * 0.02);
            }
            Finish::Gloss => {
                m.perceptual_roughness = 0.18;
                m.reflectance = 0.62;
            }
            Finish::Glass => {
                m.perceptual_roughness = 0.06;
                m.reflectance = 0.9;
                m.metallic = 0.15;
                m.alpha_mode = AlphaMode::Blend;
                m.base_color = Color::srgba_u8(r, g, b, 130);
            }
            Finish::Glow => {
                m.perceptual_roughness = 0.45;
                m.emissive = LinearRgba::rgb(lin.red * 2.4, lin.green * 2.4, lin.blue * 2.4);
            }
            Finish::Ember => {
                m.perceptual_roughness = 0.4;
                m.emissive = LinearRgba::rgb(lin.red * 5.5, lin.green * 4.0, lin.blue * 2.4);
            }
            Finish::Leaf => {
                m.perceptual_roughness = 0.72;
                m.reflectance = 0.3;
                m.double_sided = true;
            }
            Finish::Smoke => {
                m.perceptual_roughness = 1.0;
                m.reflectance = 0.0;
                m.alpha_mode = AlphaMode::Blend;
                m.base_color = Color::srgba_u8(r, g, b, 100);
            }
            Finish::Steam => {
                m.perceptual_roughness = 1.0;
                m.reflectance = 0.0;
                m.alpha_mode = AlphaMode::Blend;
                m.base_color = Color::srgba_u8(r, g, b, 62);
            }
        }
        m
    }
}

#[derive(Clone, Copy)]
pub enum Shape {
    Cube,
    Ball,
    Disc,
    Spike,
    Capsule,
    Ring,
    TorusX,
    Coin,
    /// Rounded-square pav bun built by `bun_mesh`.
    Bun,
}

use Finish::*;
use Shape::*;

#[derive(Resource, Default)]
pub struct Art {
    shapes: Vec<Handle<Mesh>>,
    colors: HashMap<(u32, u8), Handle<StandardMaterial>>,
}

impl Art {
    fn mat(&mut self, mats: &mut Assets<StandardMaterial>, color: u32, finish: Finish) -> Handle<StandardMaterial> {
        let key = (color, finish as u8);
        if let Some(h) = self.colors.get(&key) {
            return h.clone();
        }
        let h = mats.add(finish.material(color));
        self.colors.insert(key, h.clone());
        h
    }

    /// A unit shape scaled to `size`; materials are cached by colour and finish.
    fn part(&mut self, mats: &mut Assets<StandardMaterial>, shape: Shape, finish: Finish, color: u32, at: Vec3, size: Vec3) -> impl Bundle {
        let m = self.mat(mats, color, finish);
        (Mesh3d(self.shapes[shape as usize].clone()), MeshMaterial3d(m), Transform::from_translation(at).with_scale(size))
    }
}

type Part = (Shape, Finish, u32, [f32; 3], [f32; 3]);

fn build(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, parts: &[Part]) {
    for &(s, f, col, at, size) in parts {
        let child = c.spawn(art.part(mats, s, f, col, at.into(), size.into())).id();
        c.entity(root).add_child(child);
    }
}

fn attach(c: &mut Commands, parent: Entity, bundle: impl Bundle) -> Entity {
    let e = c.spawn(bundle).id();
    c.entity(parent).add_child(e);
    e
}

// ---------------------------------------------------------------------------------------------
// Small animated props (components)
// ---------------------------------------------------------------------------------------------

#[derive(Component)]
struct Actor;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RigKind {
    Body,
    Head,
    ArmL,
    ArmR,
    LegL,
    LegR,
    Tray,
    Angry,
    Coin,
}

#[derive(Component)]
struct Rig {
    kind: RigKind,
    base: Vec3,
    seed: f32,
}

#[derive(Component)]
struct Stack {
    shown: Option<(Item, u32)>,
}

#[derive(Component, Clone, Copy)]
enum Display {
    Raw,
    Ready,
    Cash,
}

#[derive(Component)]
struct ProgressBar;

#[derive(Component)]
struct BarFill;

#[derive(Clone, Copy, PartialEq)]
enum ParticleKind {
    Smoke,
    Steam,
    Spark,
    Fry,
    Orbit,
}

#[derive(Component)]
struct Particle {
    kind: ParticleKind,
    phase: f32,
}

#[derive(Component)]
struct Flame {
    base: Vec3,
    phase: f32,
}

#[derive(Component)]
struct FlickerLight {
    base: f32,
    phase: f32,
    speed: f32,
    amp: f32,
    active_only: bool,
}

#[derive(Component)]
struct Sway {
    amp: f32,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
struct FanBlade(f32);

#[derive(Component)]
struct Vehicle {
    speed: f32,
    dir: f32,
}

#[derive(Component)]
struct Wheel {
    radius: f32,
    angle: f32,
}

#[derive(Component)]
struct Bird {
    cx: f32,
    cz: f32,
    rx: f32,
    rz: f32,
    height: f32,
    speed: f32,
    phase: f32,
}

#[derive(Component)]
struct Wing {
    side: f32,
}

/// The tray of vada pav carried by the helper while holding an order.
#[derive(Component)]
struct HelperTray;

// ---------------------------------------------------------------------------------------------
// Prefab parts
// ---------------------------------------------------------------------------------------------

/// A sphere pushed towards a rounded square, the shape of a pav.
fn bun_mesh() -> Mesh {
    let mut mesh = Sphere::new(0.5).mesh().ico(3).expect("small sphere");
    if let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) {
        for p in points {
            for axis in [0, 2] {
                p[axis] = 0.5 * (p[axis] * 2.0).abs().powf(0.55).copysign(p[axis]);
            }
        }
    }
    mesh.compute_normals();
    mesh
}

/// Detailed vada pav: browned pav base, red garlic chutney, crispy batata vada with chilli bits and a glossy top pav.
const VADA_PAV_PARTS: [Part; 14] = [
    // Bottom pav: white crumb on a browned base.
    (Bun, Matte, 0xd89a48, [0.0, 0.035, 0.0], [0.5, 0.07, 0.46]),
    (Bun, Matte, 0xfff0cf, [0.0, 0.08, 0.0], [0.52, 0.11, 0.48]),
    // Red garlic chutney spilling over the edge.
    (Bun, Gloss, 0xd9481c, [0.0, 0.135, 0.0], [0.47, 0.04, 0.43]),
    (Ball, Gloss, 0xc93a14, [0.2, 0.15, 0.12], [0.08, 0.04, 0.08]),
    (Ball, Gloss, 0xe25a1e, [-0.19, 0.15, 0.15], [0.09, 0.04, 0.07]),
    (Ball, Gloss, 0xc93a14, [0.02, 0.14, 0.21], [0.1, 0.04, 0.07]),
    // Crispy batata vada with bits of green chilli.
    (Ball, Gloss, 0xe9a52c, [0.0, 0.21, 0.02], [0.43, 0.19, 0.39]),
    (Ball, Gloss, 0xf4bc45, [-0.07, 0.24, 0.1], [0.2, 0.1, 0.19]),
    (Ball, Matte, 0x55702a, [0.06, 0.22, 0.205], [0.05, 0.035, 0.03]),
    (Ball, Matte, 0x55702a, [0.18, 0.24, 0.1], [0.035, 0.03, 0.035]),
    // Top pav: soft crumb under a glossy golden dome, set back to show the filling.
    (Bun, Matte, 0xfff0cf, [0.0, 0.32, -0.04], [0.5, 0.09, 0.45]),
    (Bun, Gloss, 0xd9933f, [0.0, 0.365, -0.04], [0.52, 0.13, 0.47]),
    (Bun, Gloss, 0xb8651f, [0.0, 0.405, -0.04], [0.4, 0.07, 0.36]),
    (Ball, Gloss, 0xf7c36c, [-0.08, 0.437, 0.0], [0.11, 0.015, 0.08]),
];

const RAW_PARTS: [Part; 5] = [
    (Disc, Metal, 0xcfd5da, [0.0, 0.03, 0.0], [0.5, 0.06, 0.42]),
    (Ball, Matte, 0xf3e2b8, [0.0, 0.13, 0.0], [0.36, 0.2, 0.34]),
    (Ball, Matte, 0xead9ad, [-0.14, 0.2, 0.1], [0.16, 0.14, 0.16]),
    (Ball, Matte, 0xead9ad, [0.12, 0.21, 0.12], [0.16, 0.14, 0.16]),
    (Ball, Matte, 0x9b6a3c, [0.0, 0.22, -0.12], [0.18, 0.14, 0.16]),
];

const TRAY_PARTS: [Part; 4] = [
    (Disc, Metal, 0xcfd5da, [0.0, 0.0, 0.0], [0.66, 0.05, 0.5]),
    (Ring, Metal, 0xe4e9ed, [0.0, 0.025, 0.0], [0.66, 0.25, 0.5]),
    (Cube, Metal, 0xb9c0c6, [-0.37, 0.02, 0.0], [0.1, 0.035, 0.14]),
    (Cube, Metal, 0xb9c0c6, [0.37, 0.02, 0.0], [0.1, 0.035, 0.14]),
];

const COIN_PARTS: [Part; 4] = [
    (Coin, Gold, 0xffc83d, [0.0, 0.0, 0.0], [0.36, 0.36, 0.06]),
    (TorusX, Gold, 0xffb300, [0.0, 0.0, 0.0], [0.4, 0.4, 0.5]),
    (Ball, Gloss, 0xffe27a, [0.0, 0.0, 0.035], [0.15, 0.15, 0.07]),
    (Ball, Gloss, 0xffe27a, [0.0, 0.0, -0.035], [0.15, 0.15, 0.07]),
];

const EMOTE_COIN: [Part; 4] = [
    (Coin, Gold, 0xffc83d, [0.0, 0.0, 0.0], [0.5, 0.5, 0.07]),
    (TorusX, Gold, 0xffb300, [0.0, 0.0, 0.0], [0.56, 0.56, 0.5]),
    (Ball, Gloss, 0xffe27a, [0.0, 0.0, 0.04], [0.2, 0.2, 0.08]),
    (Ball, Gloss, 0xffe27a, [0.0, 0.0, -0.04], [0.2, 0.2, 0.08]),
];

const ANGRY_PARTS: [Part; 3] = [
    (Capsule, Glow, 0xff3b30, [0.0, 0.1, 0.0], [0.12, 0.11, 0.12]),
    (Ball, Glow, 0xff3b30, [0.0, -0.14, 0.0], [0.14, 0.14, 0.14]),
    (Ring, Glow, 0xff5a3c, [0.0, 0.0, -0.03], [0.42, 0.35, 0.42]),
];

const FOLIAGE: [Part; 7] = [
    (Ball, Leaf, 0x2f8f4a, [0.0, 0.16, 0.0], [0.64, 0.56, 0.64]),
    (Ball, Leaf, 0x3fa35a, [0.22, 0.02, 0.1], [0.46, 0.4, 0.46]),
    (Ball, Leaf, 0x2b7f43, [-0.2, 0.05, -0.08], [0.48, 0.42, 0.48]),
    (Ball, Leaf, 0x57b85f, [0.05, 0.38, -0.05], [0.42, 0.36, 0.42]),
    (Ball, Leaf, 0x49a355, [-0.12, 0.2, 0.22], [0.36, 0.3, 0.36]),
    (Ball, Gloss, 0xffa23c, [0.16, 0.3, 0.24], [0.14, 0.14, 0.14]),
    (Ball, Gloss, 0xffd24a, [-0.26, 0.34, 0.1], [0.13, 0.13, 0.13]),
];

// ---------------------------------------------------------------------------------------------
// Scenery
// ---------------------------------------------------------------------------------------------

fn scenery(mut c: Commands, mut art: ResMut<Art>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let torus = || Torus::new(0.35, 0.5).mesh().build();
    art.shapes = vec![
        meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap()),
        meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(24)),
        meshes.add(Cone::new(0.5, 1.0).mesh().resolution(24)),
        meshes.add(Capsule3d::new(0.5, 1.0).mesh()),
        meshes.add(torus()),
        meshes.add(torus().rotated_by(Quat::from_rotation_x(FRAC_PI_2))),
        meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(24).build().rotated_by(Quat::from_rotation_x(FRAC_PI_2))),
        meshes.add(bun_mesh()),
    ];

    c.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: 16.0, min_height: 14.0 },
            ..OrthographicProjection::default_3d()
        }),
        Tonemapping::TonyMcMapface,
        Msaa::Sample4,
        Transform::from_translation(CAM_OFFSET).looking_at(CAM_LOOK, Vec3::Y),
    ));
    c.spawn((
        DirectionalLight { color: Color::srgb(1.0, 0.95, 0.86), illuminance: 9000.0, shadows_enabled: true, ..default() },
        CascadeShadowConfigBuilder {
            num_cascades: 2,
            minimum_distance: 1.0,
            maximum_distance: 60.0,
            first_cascade_far_bound: 18.0,
            overlap_proportion: 0.15,
        }
        .build(),
        Transform::from_xyz(7.0, 12.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    c.insert_resource(DirectionalLightShadowMap { size: 2048 });
    c.insert_resource(AmbientLight { color: Color::srgb(0.92, 0.95, 1.0), brightness: 430.0, ..default() });

    let root = c.spawn((Transform::default(), Visibility::default())).id();
    let mut p: Vec<Part> = Vec::new();
    courtyard(&mut p);
    stall(&mut p);
    kitchen(&mut p);
    counter(&mut p);
    display_case(&mut p);
    cash_desk(&mut p);
    tables(&mut p);
    street(&mut p);
    for (x, z) in PLANTS {
        plant(&mut p, x, z);
    }
    build(&mut c, &mut art, &mut mats, root, &p);

    // Swaying foliage.
    for (i, (x, z)) in PLANTS.into_iter().enumerate() {
        sway_node(&mut c, &mut art, &mut mats, root, Vec3::new(x, 0.86, z), Sway { amp: 0.035, speed: 1.15, phase: i as f32 * 1.3 }, &FOLIAGE);
    }
    // Marigold garlands hanging from the awning.
    for k in 0..4 {
        let x = -4.5 + k as f32 * 3.0;
        let mut parts: Vec<Part> = Vec::new();
        for i in 0..7 {
            let t = (i as f32 - 3.0) * 0.44;
            let droop = 0.42 * (t / 1.4 * FRAC_PI_2).cos().max(0.0);
            let col = if i % 2 == 0 { 0xffb000 } else { 0xf4641e };
            parts.push((Ball, Cloth, col, [t, -droop - 0.1, 0.0], [0.34, 0.36, 0.34]));
            parts.push((Ball, Leaf, 0x3f8f3a, [t + 0.12, -droop - 0.02, 0.0], [0.2, 0.12, 0.16]));
            parts.push((Ball, Leaf, 0x2f7d32, [t - 0.12, -droop - 0.02, 0.0], [0.2, 0.12, 0.16]));
        }
        sway_node(&mut c, &mut art, &mut mats, root, Vec3::new(x, 2.86, -3.93), Sway { amp: 0.07, speed: 1.5, phase: k as f32 * 0.9 }, &parts);
    }
    // Warm hanging lamps.
    for (i, x) in [-5.3, -1.8, 1.8, 5.3].into_iter().enumerate() {
        let shade = if i % 2 == 0 { 0xd94f2a } else { 0x1f8a8a };
        lamp(&mut c, &mut art, &mut mats, root, Vec3::new(x, 3.06, -4.45), shade, i as f32 * 1.1);
    }
    // Pedestal fan on the left edge, blowing across the courtyard.
    fan(&mut c, &mut art, &mut mats, root, Vec3::new(-8.25, 0.0, 1.0));

    // Stove flames around the tawa.
    let tawa = Vec3::new(STOVE.x - 0.58, 1.0, STOVE.y - 0.05);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 + 0.25;
        let base = Vec3::new(tawa.x + a.cos() * 0.44, tawa.y, tawa.z + a.sin() * 0.44);
        let e = c.spawn((Transform::from_translation(base).with_scale(Vec3::ZERO), Visibility::default(), Flame { base, phase: k as f32 * 1.7 })).id();
        build(&mut c, &mut art, &mut mats, e, &[
            (Spike, Ember, 0xff7a1a, [0.0, 0.17, 0.0], [0.18, 0.34, 0.18]),
            (Spike, Glow, 0xffd24a, [0.0, 0.11, 0.12], [0.1, 0.22, 0.1]),
        ]);
        c.entity(root).add_child(e);
    }
    c.spawn((
        PointLight { color: Color::srgb(1.0, 0.55, 0.25), intensity: 30000.0, range: 6.0, ..default() },
        FlickerLight { base: 30000.0, phase: 0.0, speed: 10.0, amp: 0.3, active_only: true },
        Transform::from_xyz(STOVE.x - 0.58, 1.45, STOVE.y + 0.1),
    ));

    // Piles of ingredients, food and cash.
    for (kind, at) in [
        (Display::Raw, Vec3::new(0.22, 0.89, STOVE.y + 0.28)),
        (Display::Ready, Vec3::new(0.82, 0.89, STOVE.y + 0.28)),
        (Display::Cash, Vec3::new(CASH.x, 0.87, CASH.y + 0.26)),
    ] {
        c.spawn((Transform::from_translation(at), Visibility::default(), kind, Stack { shown: None }));
    }

    // Cooking progress bar floating above the stove, angled to face the camera.
    let bar = c.spawn((Transform::from_xyz(0.0, 2.32, -3.0).with_rotation(Quat::from_rotation_y(0.56)), Visibility::default(), ProgressBar)).id();
    build(&mut c, &mut art, &mut mats, bar, &[
        (Cube, Gold, 0xffc83d, [0.0, 0.185, 0.02], [2.4, 0.06, 0.08]),
        (Cube, Gold, 0xffc83d, [0.0, -0.185, 0.02], [2.4, 0.06, 0.08]),
        (Cube, Gold, 0xffc83d, [-1.17, 0.0, 0.02], [0.06, 0.42, 0.08]),
        (Cube, Gold, 0xffc83d, [1.17, 0.0, 0.02], [0.06, 0.42, 0.08]),
        (Cube, Matte, 0x2a1c12, [0.0, 0.0, 0.0], [2.3, 0.34, 0.07]),
        (Cube, Matte, 0x3d2a1b, [0.0, 0.0, 0.045], [2.28, 0.3, 0.04]),
        (Ball, Gloss, 0xe8b56a, [-1.42, 0.0, 0.02], [0.3, 0.14, 0.12]),
        (Ball, Gloss, 0x5aa63c, [-1.42, 0.05, 0.03], [0.26, 0.07, 0.12]),
        (Ball, Gloss, 0xc97a24, [-1.42, 0.1, 0.02], [0.28, 0.13, 0.12]),
        (Ball, Gloss, 0xe8b56a, [-1.42, 0.17, 0.02], [0.3, 0.13, 0.12]),
    ]);
    let fill = c.spawn((art.part(&mut mats, Cube, Glow, 0x4be36a, Vec3::new(-1.13, 0.0, 0.075), Vec3::new(0.001, 0.22, 0.04)), BarFill)).id();
    c.entity(bar).add_child(fill);

    // Cooking particles.
    for i in 0..6 {
        attach(&mut c, root, (art.part(&mut mats, Ball, Smoke, 0xdfe3e8, Vec3::ZERO, Vec3::ZERO), Particle { kind: ParticleKind::Smoke, phase: i as f32 / 6.0 }));
    }
    for i in 0..4 {
        attach(&mut c, root, (art.part(&mut mats, Ball, Steam, 0xf6f9fb, Vec3::ZERO, Vec3::ZERO), Particle { kind: ParticleKind::Steam, phase: i as f32 / 4.0 + 0.1 }));
    }
    for i in 0..10 {
        attach(&mut c, root, (art.part(&mut mats, Ball, Glow, 0xffd27f, Vec3::ZERO, Vec3::ZERO), Particle { kind: ParticleKind::Spark, phase: i as f32 / 10.0 + 0.05 }));
    }
    for i in 0..4 {
        attach(&mut c, root, (art.part(&mut mats, Ball, Gloss, 0xd98a2b, Vec3::ZERO, Vec3::ZERO), Particle { kind: ParticleKind::Fry, phase: i as f32 / 4.0 }));
    }
    for i in 0..6 {
        let e = c.spawn((Transform::default(), Visibility::default(), Particle { kind: ParticleKind::Orbit, phase: i as f32 / 6.0 })).id();
        build(&mut c, &mut art, &mut mats, e, &COIN_PARTS);
        c.entity(root).add_child(e);
    }

    // Traffic.
    auto_rickshaw(&mut c, &mut art, &mut mats, 1.0, 2.8, 9.62, -6.0);
    auto_rickshaw(&mut c, &mut art, &mut mats, 1.0, 2.9, 9.62, -16.5);
    car(&mut c, &mut art, &mut mats, -1.0, 2.4, 11.05, 6.0, 0x1c1f24, 0xf2c230);
    car(&mut c, &mut art, &mut mats, -1.0, 2.35, 11.05, -8.0, 0xf3efe6, 0xf3efe6);

    // Birds circling over the courtyard.
    let flocks = [
        (0.0, 4.0, 9.0, 5.0, 7.4, 0.35, 0.0, 0x3b4048u32, 0x4a505a),
        (2.0, 6.0, 7.5, 4.0, 8.1, 0.42, 2.0, 0x6b5b4a, 0x7d6b57),
        (-2.0, 2.0, 10.0, 6.0, 6.5, 0.3, 4.0, 0x3b4048, 0x4a505a),
        (0.0, 9.0, 12.0, 3.0, 6.9, 0.38, 1.2, 0x8a8f96, 0xa0a6ad),
        (1.0, 5.5, 8.2, 4.6, 7.7, 0.45, 3.3, 0x3b4048, 0x4a505a),
    ];
    for (cx, cz, rx, rz, height, speed, phase, body, wing) in flocks {
        spawn_bird(&mut c, &mut art, &mut mats, root, Bird { cx, cz, rx, rz, height, speed, phase }, body, wing);
    }
}

fn sway_node(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, parent: Entity, at: Vec3, sway: Sway, parts: &[Part]) -> Entity {
    let e = c.spawn((Transform::from_translation(at), Visibility::default(), sway)).id();
    build(c, art, mats, e, parts);
    c.entity(parent).add_child(e);
    e
}

fn plant(p: &mut Vec<Part>, x: f32, z: f32) {
    p.push((Ring, Gloss, 0xb5502a, [x, 0.42, z], [0.56, 0.5, 0.56]));
    p.push((Disc, Gloss, 0xb5502a, [x, 0.21, z], [0.5, 0.42, 0.5]));
    p.push((Disc, Matte, 0x4a3524, [x, 0.42, z], [0.46, 0.05, 0.46]));
    p.push((Capsule, Matte, 0x7a5230, [x, 0.68, z], [0.11, 0.3, 0.11]));
}

fn lamp(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, at: Vec3, shade: u32, phase: f32) {
    let e = c.spawn((Transform::from_translation(at), Visibility::default(), Sway { amp: 0.045, speed: 1.7, phase })).id();
    build(c, art, mats, e, &[
        (Cube, Matte, 0x3a3a3a, [0.0, -0.16, 0.0], [0.03, 0.32, 0.03]),
        (Disc, Metal, 0xc9a24a, [0.0, -0.34, 0.0], [0.15, 0.08, 0.15]),
        (Spike, Gloss, shade, [0.0, -0.47, 0.0], [0.48, 0.26, 0.48]),
        (Ring, Gloss, shade, [0.0, -0.6, 0.0], [0.48, 0.3, 0.48]),
        (Ball, Glow, 0xffd58a, [0.0, -0.62, 0.0], [0.18, 0.2, 0.18]),
    ]);
    let light = c.spawn((
        PointLight { color: Color::srgb(1.0, 0.76, 0.48), intensity: 24000.0, range: 7.5, ..default() },
        FlickerLight { base: 24000.0, phase, speed: 2.1, amp: 0.05, active_only: false },
        Transform::from_xyz(0.0, -0.64, 0.0),
    )).id();
    c.entity(e).add_child(light);
    c.entity(root).add_child(e);
}

fn fan(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, at: Vec3) {
    let base = c.spawn((Transform::from_translation(at), Visibility::default())).id();
    build(c, art, mats, base, &[
        (Disc, Gloss, 0x2f6e66, [0.0, 0.05, 0.0], [0.62, 0.1, 0.62]),
        (Ball, Metal, 0xcfd5da, [0.0, 0.12, 0.0], [0.2, 0.12, 0.2]),
        (Disc, Metal, 0xcfd5da, [0.0, 0.86, 0.0], [0.08, 1.52, 0.08]),
        (Ring, Metal, 0xcfd5da, [0.0, 1.0, 0.0], [0.2, 0.5, 0.2]),
    ]);
    c.entity(root).add_child(base);
    // Head: local +Y points along world +X, toward the courtyard.
    let head = c.spawn((Transform::from_translation(at + Vec3::new(0.0, 1.66, 0.0)).with_rotation(Quat::from_rotation_z(-FRAC_PI_2)), Visibility::default())).id();
    build(c, art, mats, head, &[
        (Disc, Metal, 0xdfe4e8, [0.0, -0.3, 0.0], [0.34, 0.5, 0.34]),
        (Ball, Metal, 0xcfd5da, [0.0, -0.55, 0.0], [0.32, 0.3, 0.32]),
        (Ball, Gloss, 0x2f6e66, [0.0, -0.72, 0.0], [0.26, 0.2, 0.26]),
        (Ring, Metal, 0xcfd5da, [0.0, -0.02, 0.0], [1.24, 0.35, 1.24]),
        (Ring, Metal, 0xcfd5da, [0.0, -0.02, 0.0], [0.88, 0.3, 0.88]),
        (Ring, Metal, 0xcfd5da, [0.0, -0.02, 0.0], [0.52, 0.3, 0.52]),
        (Cube, Metal, 0xcfd5da, [0.0, -0.02, 0.0], [1.2, 0.035, 0.035]),
        (Cube, Metal, 0xcfd5da, [0.0, -0.02, 0.0], [0.035, 0.035, 1.2]),
        (Ball, Gloss, 0x2f6e66, [0.0, -0.02, 0.0], [0.2, 0.08, 0.2]),
    ]);
    c.entity(root).add_child(head);
    let rotor = c.spawn((Transform::from_translation(Vec3::new(0.0, 0.03, 0.0)), Visibility::default(), FanBlade(11.0))).id();
    build(c, art, mats, rotor, &[
        (Ball, Gloss, 0x2f6e66, [0.0, 0.0, 0.0], [0.18, 0.14, 0.18]),
        (Cube, Gloss, 0x9adfe0, [0.0, 0.0, 0.4], [0.15, 0.025, 0.56]),
        (Cube, Gloss, 0x9adfe0, [0.0, 0.0, -0.4], [0.15, 0.025, 0.56]),
        (Cube, Gloss, 0x9adfe0, [0.4, 0.0, 0.0], [0.56, 0.025, 0.15]),
        (Cube, Gloss, 0x9adfe0, [-0.4, 0.0, 0.0], [0.56, 0.025, 0.15]),
    ]);
    c.entity(head).add_child(rotor);
}

// ---------------------------------------------------------------------------------------------
// Static diorama pieces
// ---------------------------------------------------------------------------------------------

fn courtyard(p: &mut Vec<Part>) {
    // Earth plinth + dark grout under the checker tiles.
    p.push((Cube, Matte, 0x4a3a2c, [0.0, -0.18, 3.9], [29.0, 0.28, 20.2]));
    for col in 0..8 {
        for row in 0..7 {
            let x = -7.0 + col as f32 * 2.0;
            let z = -4.5 + row as f32 * 2.0;
            let c = if (col + row) % 2 == 0 { 0xe6d2ad } else { 0xc9895f };
            p.push((Cube, Matte, c, [x, -0.035, z], [1.96, 0.07, 1.96]));
        }
    }
}

fn stall(p: &mut Vec<Part>) {
    // Striped back wall.
    for i in 0..13 {
        let x = -6.0 + i as f32;
        let col = if i % 2 == 0 { 0xc65a3a } else { 0xf2dfbd };
        p.push((Cube, Cloth, col, [x, 1.45, -5.3], [0.97, 2.9, 0.14]));
    }
    p.push((Cube, Matte, 0x6b4226, [0.0, 0.22, -5.21], [13.2, 0.44, 0.08]));
    p.push((Cube, Gloss, 0xc99a4a, [0.0, 0.46, -5.19], [13.0, 0.05, 0.06]));
    p.push((Cube, Matte, 0x5a3a22, [0.0, 2.95, -5.23], [13.3, 0.18, 0.2]));
    // Side posts with brass finials.
    for x in [-6.55, 6.55] {
        p.push((Cube, Matte, 0x5a3a22, [x, 1.5, -5.2], [0.28, 3.0, 0.3]));
        p.push((Cube, Matte, 0x5a3a22, [x, 1.55, -4.1], [0.24, 3.1, 0.24]));
        p.push((Ball, Gold, 0xffc83d, [x, 3.16, -4.1], [0.34, 0.34, 0.34]));
        p.push((Cube, Matte, 0x6b4226, [x, 0.06, -4.1], [0.42, 0.12, 0.42]));
    }
    // Striped canopy and scalloped valance.
    for i in 0..13 {
        let x = -6.0 + i as f32;
        let col = if i % 2 == 0 { 0xf4791f } else { 0xfff3dc };
        p.push((Cube, Cloth, col, [x, 3.1, -4.6], [1.0, 0.07, 1.2]));
        p.push((Cube, Cloth, col, [x, 2.92, -4.0], [1.0, 0.3, 0.06]));
        p.push((Ball, Cloth, col, [x, 2.78, -4.0], [0.52, 0.28, 0.09]));
    }
    // Signboard above the awning.
    p.push((Cube, Matte, 0x8a4a22, [0.0, 3.42, -4.55], [4.3, 0.86, 0.1]));
    p.push((Cube, Gloss, 0xfff1d2, [0.0, 3.42, -4.49], [4.1, 0.7, 0.08]));
    for i in 0..7 {
        let x = -1.2 + i as f32 * 0.4;
        let h = if i % 2 == 0 { 0.36 } else { 0.28 };
        p.push((Cube, Gloss, 0xd94f2a, [x, 3.42, -4.44], [0.26, h, 0.04]));
    }
    p.push((Ball, Gloss, 0xe8b56a, [-1.78, 3.3, -4.43], [0.32, 0.16, 0.05]));
    p.push((Ball, Gloss, 0x5aa63c, [-1.78, 3.36, -4.43], [0.28, 0.07, 0.05]));
    p.push((Ball, Gloss, 0xc97a24, [-1.78, 3.43, -4.43], [0.3, 0.14, 0.05]));
    p.push((Ball, Gloss, 0xe8b56a, [-1.78, 3.5, -4.43], [0.32, 0.14, 0.05]));
    p.push((Cube, Gloss, 0x2f7d4f, [1.78, 3.42, -4.43], [0.3, 0.38, 0.05]));
    p.push((Ball, Gold, 0xffc83d, [1.72, 3.5, -4.39], [0.07, 0.07, 0.04]));
    p.push((Ball, Gold, 0xffc83d, [1.84, 3.5, -4.39], [0.07, 0.07, 0.04]));
    p.push((Cube, Gold, 0xffc83d, [1.78, 3.4, -4.39], [0.2, 0.05, 0.04]));
    // Chalkboard menu on the right side of the wall.
    p.push((Cube, Matte, 0x6b4226, [4.35, 2.0, -5.2], [1.9, 1.35, 0.08]));
    p.push((Cube, Gloss, 0x22302b, [4.35, 2.0, -5.15], [1.72, 1.17, 0.05]));
    p.push((Cube, Gloss, 0xfff3d6, [4.35, 2.42, -5.12], [1.1, 0.1, 0.02]));
    p.push((Cube, Gloss, 0xffd27f, [4.35, 2.25, -5.12], [0.7, 0.06, 0.02]));
    for i in 0..3 {
        let y = 2.04 - i as f32 * 0.19;
        p.push((Cube, Gloss, 0xe8e2d0, [4.16, y, -5.12], [0.56 - i as f32 * 0.07, 0.055, 0.02]));
        p.push((Cube, Gloss, 0xffb84d, [4.95, y, -5.12], [0.22, 0.055, 0.02]));
    }
    p.push((Ball, Gloss, 0xefbf75, [3.62, 1.86, -5.12], [0.3, 0.13, 0.03]));
    p.push((Ball, Gloss, 0xc97a24, [3.62, 1.95, -5.12], [0.3, 0.12, 0.03]));
    p.push((Ball, Gloss, 0x5aa63c, [3.62, 2.0, -5.12], [0.27, 0.06, 0.03]));
    p.push((Ball, Gloss, 0xefbf75, [3.62, 2.07, -5.12], [0.3, 0.14, 0.03]));
    p.push((Cube, Matte, 0x8a5a32, [4.35, 1.31, -5.1], [1.6, 0.07, 0.16]));
}

fn kitchen(p: &mut Vec<Part>) {
    // ---------------- Pantry shelf ----------------
    let (px, pz) = PANTRY_POS;
    p.push((Cube, Matte, 0x8a5a32, [px, 0.3, pz], [1.6, 0.6, 1.12]));
    p.push((Cube, Gloss, 0xa9713f, [px, 0.63, pz], [1.7, 0.07, 1.2]));
    for dx in [-0.42f32, 0.42] {
        p.push((Cube, Matte, 0x9c6a3d, [px + dx, 0.3, pz + 0.57], [0.7, 0.42, 0.05]));
        p.push((Ball, Gold, 0xffc83d, [px + dx * 0.55, 0.3, pz + 0.61], [0.07, 0.07, 0.05]));
    }
    for dx in [-0.76f32, 0.76] {
        p.push((Cube, Matte, 0x6b4226, [px + dx, 0.95, pz - 0.46], [0.1, 0.7, 0.1]));
        p.push((Cube, Matte, 0x6b4226, [px + dx, 0.95, pz + 0.42], [0.1, 0.7, 0.1]));
    }
    p.push((Cube, Gloss, 0xa9713f, [px, 1.27, pz - 0.02], [1.68, 0.07, 0.96]));
    // Masala jars on the upper shelf.
    for (col, dx) in [(0xe8b530u32, -0.52f32), (0xd9432f, -0.17), (0x6b8f3a, 0.18), (0x8a5a32, 0.53)] {
        p.push((Disc, Gloss, col, [px + dx, 1.48, pz - 0.05], [0.26, 0.34, 0.26]));
        p.push((Ball, Gloss, col, [px + dx, 1.66, pz - 0.05], [0.26, 0.14, 0.26]));
        p.push((Disc, Metal, 0xd7dde2, [px + dx, 1.74, pz - 0.05], [0.28, 0.06, 0.28]));
    }
    // Flour sacks.
    p.push((Ball, Cloth, 0xe9dcc0, [px - 0.42, 0.93, pz - 0.08], [0.58, 0.62, 0.56]));
    p.push((Ball, Cloth, 0xe9dcc0, [px - 0.42, 1.22, pz - 0.08], [0.24, 0.18, 0.22]));
    p.push((Ring, Cloth, 0xc0392b, [px - 0.42, 1.14, pz - 0.08], [0.32, 0.6, 0.32]));
    p.push((Ball, Cloth, 0xd9c39a, [px + 0.02, 0.9, pz - 0.26], [0.5, 0.5, 0.46]));
    p.push((Ball, Cloth, 0xd9c39a, [px + 0.02, 1.16, pz - 0.26], [0.2, 0.16, 0.2]));
    p.push((Ring, Cloth, 0x2f7d4f, [px + 0.02, 1.08, pz - 0.26], [0.28, 0.6, 0.28]));
    // Basket of potatoes.
    p.push((Disc, Matte, 0xb5854a, [px + 0.44, 0.74, pz + 0.26], [0.5, 0.18, 0.5]));
    p.push((Ring, Matte, 0x8a5f2e, [px + 0.44, 0.83, pz + 0.26], [0.52, 0.5, 0.52]));
    for (dx, dz, y) in [(-0.1f32, 0.05f32, 0.87f32), (0.08, 0.1, 0.87), (0.0, -0.08, 0.88), (0.12, -0.08, 0.95), (-0.06, 0.02, 0.95)] {
        p.push((Ball, Skin, 0xd2a86a, [px + 0.44 + dx, y, pz + 0.26 + dz], [0.18, 0.15, 0.18]));
    }
    // Tomatoes and lemons on the counter.
    for (col, dx, dz, y) in [
        (0xd9382cu32, -0.62f32, 0.3f32, 0.74f32),
        (0xe0442f, -0.44, 0.38, 0.74),
        (0xc9302a, -0.53, 0.24, 0.86),
        (0xf2d13a, -0.22, 0.38, 0.71),
        (0xf6dc4e, -0.08, 0.32, 0.71),
    ] {
        p.push((Ball, Gloss, col, [px + dx, y, pz + dz], [0.17, 0.16, 0.17]));
    }

    // ---------------- Stove ----------------
    let (sx, sz) = (STOVE.x, STOVE.y);
    p.push((Cube, Metal, 0x9aa3ab, [sx, 0.44, sz], [2.3, 0.74, 1.02]));
    p.push((Cube, Gloss, 0xd7dde2, [sx, 0.85, sz], [2.4, 0.08, 1.12]));
    p.push((Cube, Gloss, 0xbfc7ce, [sx, 0.2, sz], [2.1, 0.05, 0.86]));
    for dx in [-1.02f32, 1.02] {
        for dz in [-0.4f32, 0.4] {
            p.push((Ball, Matte, 0x2b2f33, [sx + dx, 0.05, sz + dz], [0.14, 0.14, 0.14]));
        }
    }
    for dx in [-0.7f32, 0.0, 0.7] {
        p.push((Cube, Metal, 0x7d858c, [sx + dx, 0.46, sz + 0.52], [0.56, 0.5, 0.03]));
        p.push((Cube, Gold, 0xffc83d, [sx + dx, 0.68, sz + 0.545], [0.3, 0.035, 0.04]));
    }
    // Red LPG cylinder beside the trolley.
    p.push((Disc, Gloss, 0xd6483a, [sx + 1.0, 0.3, sz + 0.66], [0.38, 0.56, 0.38]));
    p.push((Ball, Gloss, 0xd6483a, [sx + 1.0, 0.58, sz + 0.66], [0.38, 0.2, 0.38]));
    p.push((Disc, Metal, 0xc9ccd0, [sx + 1.0, 0.7, sz + 0.66], [0.14, 0.1, 0.14]));
    p.push((Ring, Metal, 0x3a3f44, [sx + 1.0, 0.77, sz + 0.66], [0.28, 0.5, 0.28]));
    // Burner, tawa and handle.
    p.push((Disc, Matte, 0x2b2b2e, [sx - 0.58, 0.91, sz - 0.05], [0.94, 0.05, 0.94]));
    p.push((Ring, Metal, 0x6f767d, [sx - 0.58, 0.94, sz - 0.05], [0.6, 0.4, 0.6]));
    p.push((Disc, Gloss, 0x3a3b40, [sx - 0.58, 0.985, sz - 0.05], [1.02, 0.06, 1.02]));
    p.push((Ring, Gloss, 0x4a4b50, [sx - 0.58, 1.01, sz - 0.05], [1.02, 0.3, 1.02]));
    p.push((Cube, Matte, 0x7a4a26, [sx - 0.02, 1.0, sz - 0.05], [0.26, 0.06, 0.1]));
    p.push((Ball, Metal, 0xbfc7ce, [sx - 0.02, 1.0, sz - 0.05], [0.1, 0.07, 0.12]));
}

fn counter(p: &mut Vec<Part>) {
    let cz = COUNTER.y;
    p.push((Cube, Matte, 0x9c5b33, [0.0, 0.38, cz], [4.4, 0.76, 0.78]));
    for dx in [-1.45f32, 0.0, 1.45] {
        p.push((Cube, Matte, 0x7a4324, [dx, 0.4, cz + 0.4], [1.2, 0.5, 0.04]));
        p.push((Cube, Matte, 0xa86a3e, [dx, 0.4, cz + 0.415], [1.06, 0.36, 0.03]));
        p.push((Ball, Gold, 0xffc83d, [dx + 0.36, 0.4, cz + 0.45], [0.09, 0.09, 0.06]));
    }
    for dx in [-2.12f32, 2.12] {
        p.push((Disc, Gloss, 0xb06a3c, [dx, 0.4, cz + 0.38], [0.18, 0.8, 0.18]));
        p.push((Cube, Gold, 0xffc83d, [dx, 0.04, cz + 0.38], [0.24, 0.08, 0.24]));
    }
    p.push((Cube, Gloss, 0xf0e5cf, [0.0, 0.8, cz], [4.6, 0.08, 0.95]));
    p.push((Cube, Gold, 0xffc83d, [0.0, 0.755, cz], [4.64, 0.03, 0.99]));
    p.push((Cube, Cloth, 0xe8641f, [0.0, 0.843, cz], [2.0, 0.02, 0.66]));
    p.push((Cube, Cloth, 0xf7c548, [-0.72, 0.847, cz], [0.07, 0.02, 0.66]));
    p.push((Cube, Cloth, 0xf7c548, [0.72, 0.847, cz], [0.07, 0.02, 0.66]));
    // Stack of steel plates.
    for i in 0..4 {
        p.push((Disc, Gloss, 0xdfe4e8, [1.72, 0.855 + i as f32 * 0.035, cz + 0.02], [0.46, 0.035, 0.46]));
    }
    // Brass bell.
    p.push((Disc, Gold, 0xffc83d, [-1.78, 0.855, cz + 0.05], [0.3, 0.04, 0.3]));
    p.push((Ball, Gold, 0xffc83d, [-1.78, 0.95, cz + 0.05], [0.28, 0.24, 0.28]));
    p.push((Ball, Gold, 0xffc83d, [-1.78, 1.09, cz + 0.05], [0.08, 0.1, 0.08]));
    // Chutney bowls on the runner.
    for (col, x) in [(0x5aa63c, -0.95f32), (0xb5372a, -0.62)] {
        p.push((Disc, Metal, 0xdfe4e8, [x, 0.885, cz + 0.16], [0.28, 0.09, 0.28]));
        p.push((Disc, Gloss, col, [x, 0.925, cz + 0.16], [0.22, 0.04, 0.22]));
    }
    // Glass jar full of snacks.
    p.push((Disc, Metal, 0xdfe4e8, [1.02, 0.87, cz - 0.08], [0.4, 0.06, 0.4]));
    p.push((Ball, Gloss, 0xe8b56a, [1.02, 0.98, cz - 0.08], [0.3, 0.2, 0.3]));
    p.push((Ball, Gloss, 0xd98a2b, [0.96, 1.1, cz - 0.08], [0.24, 0.16, 0.24]));
    p.push((Ball, Gloss, 0xe8b56a, [1.09, 1.1, cz - 0.1], [0.2, 0.14, 0.2]));
    p.push((Disc, Glass, 0xcfeeff, [1.02, 1.14, cz - 0.08], [0.44, 0.44, 0.44]));
    p.push((Disc, Metal, 0xdfe4e8, [1.02, 1.39, cz - 0.08], [0.4, 0.07, 0.4]));
    p.push((Ball, Gold, 0xffc83d, [1.02, 1.46, cz - 0.08], [0.11, 0.11, 0.11]));
}

fn display_case(p: &mut Vec<Part>) {
    // Glass snack display beside the counter, with snacks on two shelves.
    let (x, z) = (DISPLAY.x, DISPLAY.y);
    p.push((Cube, Gloss, 0xd9782e, [x, 0.3, z], [1.4, 0.6, 0.8]));
    p.push((Cube, Cloth, 0x5a2e6e, [x, 1.0, z - 0.35], [1.4, 0.8, 0.08]));
    p.push((Cube, Gloss, 0xd9782e, [x, 1.43, z - 0.15], [1.45, 0.08, 0.55]));
    p.push((Cube, Gloss, 0xf5e9d0, [x, 1.0, z - 0.05], [1.35, 0.04, 0.55]));
    p.push((Cube, Gloss, 0xd9782e, [x - 0.69, 1.0, z + 0.1], [0.05, 0.8, 0.05]));
    p.push((Cube, Gloss, 0xd9782e, [x + 0.69, 1.0, z + 0.1], [0.05, 0.8, 0.05]));
    for i in 0..5 {
        let sx = x - 0.5 + 0.25 * i as f32;
        p.push((Ball, Gloss, [0xe9a52c, 0xd9481c, 0x55a02a][i % 3], [sx, 0.72, z], [0.22, 0.2, 0.22]));
        p.push((Disc, Gloss, [0xff4f8b, 0x3ee6d0, 0xffd21f][i % 3], [sx, 1.14, z], [0.17, 0.24, 0.17]));
    }
}

fn cash_desk(p: &mut Vec<Part>) {
    let (x, z) = (CASH.x, CASH.y);
    p.push((Cube, Matte, 0xa9713f, [x, 0.4, z], [0.94, 0.8, 0.94]));
    p.push((Cube, Gloss, 0x6b4226, [x, 0.835, z], [1.02, 0.07, 1.02]));
    p.push((Cube, Gloss, 0xc98a52, [x, 0.6, z + 0.48], [0.66, 0.24, 0.04]));
    p.push((Ball, Gold, 0xffc83d, [x, 0.6, z + 0.52], [0.1, 0.1, 0.07]));
    p.push((Cube, Gold, 0xffc83d, [x, 0.76, z + 0.475], [0.98, 0.025, 0.02]));
    for dx in [-0.4f32, 0.4] {
        for dz in [-0.4f32, 0.4] {
            p.push((Ball, Gold, 0xffc83d, [x + dx, 0.04, z + dz], [0.12, 0.08, 0.12]));
        }
    }
    // Black cash register with keys and a glowing display.
    p.push((Cube, Matte, 0x39414a, [x, 0.9, z - 0.22], [0.7, 0.08, 0.52]));
    p.push((Cube, Gloss, 0x4b5560, [x, 1.04, z - 0.22], [0.64, 0.34, 0.46]));
    p.push((Cube, Gloss, 0x5c6773, [x, 1.26, z - 0.34], [0.56, 0.2, 0.2]));
    p.push((Cube, Glow, 0x8fe3b0, [x, 1.275, z - 0.235], [0.4, 0.11, 0.02]));
    for i in 0..3 {
        for j in 0..2 {
            p.push((Cube, Gloss, 0xf5e6c8, [x - 0.18 + i as f32 * 0.18, 1.225, z - 0.09 + j as f32 * 0.1], [0.1, 0.05, 0.07]));
        }
    }
    p.push((Ball, Gold, 0xffc83d, [x - 0.25, 1.225, z - 0.21], [0.1, 0.05, 0.1]));
}

fn tables(p: &mut Vec<Part>) {
    for t in TABLES {
        let (x, z) = (t.x, t.y);
        p.push((Disc, Metal, 0x2b6e62, [x, 0.045, z], [0.62, 0.09, 0.62]));
        p.push((Ring, Metal, 0x2b6e62, [x, 0.09, z], [0.58, 0.5, 0.58]));
        p.push((Disc, Metal, 0x3a8a7c, [x, 0.38, z], [0.13, 0.62, 0.13]));
        p.push((Ball, Gold, 0xffc83d, [x, 0.3, z], [0.2, 0.1, 0.2]));
        p.push((Disc, Metal, 0x2b6e62, [x, 0.68, z], [0.5, 0.06, 0.5]));
        p.push((Disc, Gloss, 0x1f8a8a, [x, 0.74, z], [1.4, 0.08, 1.4]));
        p.push((Ring, Gloss, 0x1a7575, [x, 0.75, z], [1.4, 0.45, 1.4]));
        p.push((Disc, Gloss, 0x27a0a0, [x, 0.782, z], [1.0, 0.012, 1.0]));
        for s in [-1.0f32, 1.0] {
            p.push((Disc, Gloss, 0xf5f0e6, [x + s * 0.3, 0.795, z + 0.06], [0.42, 0.035, 0.42]));
            p.push((Disc, Gloss, 0xd9d2c4, [x + s * 0.3, 0.8, z + 0.06], [0.28, 0.03, 0.28]));
            p.push((Disc, Metal, 0xd7dde2, [x + s * 0.34, 0.87, z - 0.22], [0.11, 0.17, 0.11]));
            p.push((Cube, Metal, 0xd7dde2, [x + s * 0.5, 0.8, z + 0.06], [0.04, 0.02, 0.2]));
        }
        p.push((Ball, Gloss, 0x2f6b5e, [x, 0.88, z - 0.12], [0.16, 0.2, 0.16]));
        p.push((Capsule, Leaf, 0x3f8f3a, [x, 1.02, z - 0.12], [0.04, 0.1, 0.04]));
        p.push((Ball, Gloss, 0xff8a3c, [x, 1.1, z - 0.12], [0.16, 0.15, 0.16]));
        p.push((Ball, Gold, 0xffc83d, [x, 1.1, z - 0.12], [0.06, 0.06, 0.06]));
        for s in [-1.0f32, 1.0] {
            let (qx, qz) = (x + s * 0.98, z + 0.12);
            p.push((Ring, Matte, 0x8a5a32, [qx, 0.46, qz], [0.46, 0.5, 0.46]));
            p.push((Disc, Gloss, 0xb07a4a, [qx, 0.44, qz], [0.46, 0.08, 0.46]));
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0 + 0.4;
                p.push((Disc, Metal, 0x2b6e62, [qx + a.cos() * 0.15, 0.21, qz + a.sin() * 0.15], [0.05, 0.42, 0.05]));
            }
        }
    }
}

fn street(p: &mut Vec<Part>) {
    // Road, kerbs, lane markings and pavement.
    p.push((Cube, Matte, 0x54585e, [0.0, -0.09, 10.2], [29.0, 0.16, 3.3]));
    p.push((Cube, Matte, 0xa7a39b, [0.0, 0.0, 8.5], [17.4, 0.2, 0.22]));
    p.push((Cube, Matte, 0xa7a39b, [0.0, 0.0, 11.95], [29.0, 0.2, 0.22]));
    p.push((Cube, Matte, 0xb9ad9c, [0.0, -0.03, 12.75], [29.0, 0.18, 1.5]));
    for i in -5..=5 {
        p.push((Cube, Matte, 0xf0e6cc, [i as f32 * 2.4, -0.01, 10.3], [1.2, 0.02, 0.14]));
    }
    p.push((Cube, Matte, 0xe6dcc4, [0.0, -0.01, 8.78], [28.0, 0.02, 0.08]));
    p.push((Cube, Matte, 0xe6dcc4, [0.0, -0.01, 11.68], [28.0, 0.02, 0.08]));
    // Low boundary hedges along the sides of the courtyard.
    for s in [-1.0f32, 1.0] {
        p.push((Cube, Matte, 0x9a8f80, [s * 8.78, 0.22, 1.4], [0.5, 0.5, 14.0]));
        for k in 0..9 {
            let z = -5.0 + k as f32 * 1.6;
            let col = if k % 2 == 0 { 0x2f8f4a } else { 0x3fa35a };
            p.push((Ball, Leaf, col, [s * 8.78, 0.64, z], [0.72, 0.5, 1.45]));
        }
    }
    // Bollards along the far kerb.
    for i in -6..=6 {
        let x = -12.0 + i as f32 * 2.0;
        p.push((Disc, Gloss, 0x2b2f33, [x, 0.3, 12.2], [0.16, 0.5, 0.16]));
        p.push((Ball, Gold, 0xffc83d, [x, 0.57, 12.2], [0.18, 0.12, 0.18]));
    }
    // Chai tapri on the far pavement.
    let (cx, cz) = (6.0f32, 12.88f32);
    p.push((Cube, Matte, 0x8a5a32, [cx, 0.68, cz], [1.3, 0.72, 0.7]));
    p.push((Cube, Gloss, 0xa9713f, [cx, 1.05, cz], [1.42, 0.06, 0.8]));
    for s in [-0.45f32, 0.45] {
        p.push((TorusX, Gloss, 0x2b2b2e, [cx + s, 0.34, cz - 0.38], [0.62, 0.62, 0.7]));
        p.push((Coin, Gold, 0xffc83d, [cx + s, 0.34, cz - 0.38], [0.22, 0.22, 0.2]));
        p.push((Cube, Matte, 0x6b4226, [cx + s, 1.3, cz - 0.34], [0.05, 0.5, 0.05]));
        p.push((Cube, Matte, 0x6b4226, [cx + s, 1.3, cz + 0.34], [0.05, 0.5, 0.05]));
    }
    for i in 0..4 {
        let col = if i % 2 == 0 { 0xd94f2a } else { 0xfff1dc };
        let x = cx - 0.48 + i as f32 * 0.32;
        p.push((Cube, Cloth, col, [x, 1.58, cz], [0.32, 0.05, 0.82]));
        p.push((Cube, Cloth, col, [x, 1.47, cz + 0.39], [0.32, 0.18, 0.05]));
    }
    p.push((Disc, Matte, 0x2b2b2e, [cx - 0.25, 1.09, cz - 0.05], [0.3, 0.07, 0.3]));
    p.push((Ball, Metal, 0xd7dde2, [cx - 0.25, 1.24, cz - 0.05], [0.32, 0.3, 0.32]));
    p.push((Cube, Metal, 0xd7dde2, [cx - 0.45, 1.26, cz - 0.05], [0.16, 0.06, 0.07]));
    p.push((Ball, Gold, 0xffc83d, [cx - 0.25, 1.43, cz - 0.05], [0.07, 0.07, 0.07]));
    for i in 0..4 {
        p.push((Disc, Glass, 0xe8f4f8, [cx + 0.2 + i as f32 * 0.14, 1.13, cz + 0.1], [0.09, 0.13, 0.09]));
    }
    // Bench on the far pavement.
    let (bx, bz) = (-2.4f32, 12.85f32);
    p.push((Cube, Gloss, 0xb07a4a, [bx, 0.44, bz], [1.4, 0.08, 0.42]));
    p.push((Cube, Gloss, 0xb07a4a, [bx, 0.74, bz + 0.2], [1.4, 0.4, 0.08]));
    for s in [-0.55f32, 0.55] {
        p.push((Cube, Metal, 0x2b6e62, [bx + s, 0.22, bz], [0.08, 0.42, 0.38]));
    }
    // Palm trees on the far pavement.
    for (tx, tz) in [(-7.0f32, 12.95f32), (-12.2, 12.95), (11.6, 12.95)] {
        p.push((Disc, Matte, 0x8a6a44, [tx, 0.86, tz], [0.22, 1.6, 0.22]));
        p.push((Ball, Matte, 0x6b5236, [tx, 1.66, tz], [0.34, 0.2, 0.34]));
        for (dx, dz, sx, sz) in [(0.5f32, 0.0f32, 1.0f32, 0.3f32), (-0.5, 0.0, 1.0, 0.3), (0.0, 0.5, 0.3, 1.0), (0.0, -0.5, 0.3, 1.0)] {
            p.push((Ball, Leaf, 0x3f8f3a, [tx + dx, 1.94, tz + dz], [sx, 0.12, sz]));
        }
        for (dx, dz) in [(0.86f32, 0.0f32), (-0.86, 0.0), (0.0, 0.86), (0.0, -0.86)] {
            p.push((Ball, Leaf, 0x57b85f, [tx + dx, 1.84, tz + dz], [0.34, 0.12, 0.34]));
        }
        p.push((Ball, Leaf, 0x2f8f4a, [tx, 2.02, tz], [0.5, 0.26, 0.5]));
        for a in 0..3 {
            let ang = a as f32 * TAU / 3.0 + 0.5;
            p.push((Ball, Matte, 0x6b4a2a, [tx + ang.cos() * 0.13, 1.78, tz + ang.sin() * 0.13], [0.17, 0.17, 0.17]));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Vehicles and birds
// ---------------------------------------------------------------------------------------------

fn wheel(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, parent: Entity, at: Vec3, radius: f32, hub_col: u32) {
    let w = c.spawn((Transform::from_translation(at), Visibility::default(), Wheel { radius, angle: 0.0 })).id();
    build(c, art, mats, w, &[
        (TorusX, Matte, 0x1d1d20, [0.0, 0.0, 0.0], [radius * 2.0, radius * 2.0, radius * 4.0]),
        (Coin, Metal, hub_col, [0.0, 0.0, 0.0], [radius * 1.25, radius * 1.25, radius * 0.9]),
        (Cube, Metal, hub_col, [0.0, 0.0, radius * 0.22], [radius * 0.95, radius * 0.16, radius * 0.14]),
        (Cube, Metal, hub_col, [0.0, 0.0, radius * 0.22], [radius * 0.16, radius * 0.95, radius * 0.14]),
        (Ball, Gold, 0xffc83d, [0.0, 0.0, radius * 0.36], [radius * 0.35, radius * 0.35, radius * 0.3]),
    ]);
    c.entity(parent).add_child(w);
}

fn auto_rickshaw(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, dir: f32, speed: f32, lane_z: f32, start_x: f32) {
    let rot = if dir < 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
    let root = c.spawn((Transform::from_xyz(start_x, 0.0, lane_z).with_rotation(rot), Visibility::default(), Vehicle { speed, dir })).id();
    let green = 0x2f8f4a;
    let yellow = 0xf6c623;
    build(c, art, mats, root, &[
        (Cube, Gloss, 0x24272b, [0.0, 0.3, 0.0], [1.75, 0.16, 0.8]),
        (Cube, Gloss, yellow, [-0.22, 0.7, 0.0], [1.22, 0.62, 0.86]),
        (Ball, Gloss, yellow, [-0.22, 1.02, 0.0], [1.24, 0.36, 0.88]),
        (Cube, Gloss, green, [-0.22, 0.42, 0.0], [1.26, 0.2, 0.9]),
        (Cube, Gloss, yellow, [0.62, 0.66, 0.0], [0.5, 0.42, 0.78]),
        (Ball, Gloss, yellow, [0.66, 0.84, 0.0], [0.5, 0.48, 0.8]),
        (Ball, Gloss, green, [0.72, 0.44, 0.0], [0.46, 0.3, 0.3]),
        (Cube, Glass, 0xa8dcec, [0.64, 1.04, 0.0], [0.07, 0.46, 0.7]),
        (Cube, Glass, 0xa8dcec, [-0.2, 0.95, 0.45], [0.82, 0.42, 0.04]),
        (Cube, Glass, 0xa8dcec, [-0.2, 0.95, -0.45], [0.82, 0.42, 0.04]),
        // Driver
        (Ball, Cloth, 0x8a5a32, [0.2, 0.64, 0.0], [0.42, 0.3, 0.5]),
        (Capsule, Cloth, 0x3b6ea5, [0.22, 0.95, 0.0], [0.42, 0.28, 0.36]),
        (Ball, Skin, 0xc68a5e, [0.22, 1.28, 0.0], [0.32, 0.34, 0.32]),
        (Ball, Cloth, 0x2b2f33, [0.22, 1.42, 0.0], [0.34, 0.18, 0.34]),
        (Ball, Skin, 0xc68a5e, [0.62, 0.96, 0.2], [0.13, 0.13, 0.13]),
        (Ball, Skin, 0xc68a5e, [0.62, 0.96, -0.2], [0.13, 0.13, 0.13]),
        (Cube, Metal, 0x3a3f44, [0.66, 0.95, 0.0], [0.06, 0.06, 0.52]),
        // Canopy and its supports
        (Ball, Cloth, 0x26292e, [-0.1, 1.32, 0.0], [1.36, 0.4, 0.96]),
        (Cube, Metal, 0x3a3f44, [0.55, 1.14, 0.36], [0.05, 0.42, 0.05]),
        (Cube, Metal, 0x3a3f44, [0.55, 1.14, -0.36], [0.05, 0.42, 0.05]),
        (Cube, Metal, 0x3a3f44, [-0.75, 1.14, 0.4], [0.05, 0.42, 0.05]),
        (Cube, Metal, 0x3a3f44, [-0.75, 1.14, -0.4], [0.05, 0.42, 0.05]),
        // Lights, bumper, plates
        (Ball, Glow, 0xfff0b8, [0.87, 0.84, 0.0], [0.2, 0.2, 0.2]),
        (Ball, Glow, 0xff9a2e, [0.84, 0.62, 0.28], [0.08, 0.08, 0.08]),
        (Ball, Glow, 0xff9a2e, [0.84, 0.62, -0.28], [0.08, 0.08, 0.08]),
        (Ball, Glow, 0xff3b30, [-0.85, 0.68, 0.32], [0.09, 0.12, 0.12]),
        (Ball, Glow, 0xff3b30, [-0.85, 0.68, -0.32], [0.09, 0.12, 0.12]),
        (Cube, Metal, 0xc8ccd0, [-0.88, 0.34, 0.0], [0.1, 0.1, 0.8]),
        (Cube, Gloss, 0xf5e6c8, [0.9, 0.45, 0.0], [0.03, 0.14, 0.36]),
    ]);
    wheel(c, art, mats, root, Vec3::new(0.62, 0.24, 0.0), 0.24, 0xd7dde2);
    wheel(c, art, mats, root, Vec3::new(-0.55, 0.28, 0.46), 0.28, 0xd7dde2);
    wheel(c, art, mats, root, Vec3::new(-0.55, 0.28, -0.46), 0.28, 0xd7dde2);
}

#[allow(clippy::too_many_arguments)]
fn car(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, dir: f32, speed: f32, lane_z: f32, start_x: f32, body: u32, roof: u32) {
    let rot = if dir < 0.0 { Quat::from_rotation_y(PI) } else { Quat::IDENTITY };
    let root = c.spawn((Transform::from_xyz(start_x, 0.0, lane_z).with_rotation(rot), Visibility::default(), Vehicle { speed, dir })).id();
    build(c, art, mats, root, &[
        (Cube, Gloss, body, [0.0, 0.56, 0.0], [2.55, 0.44, 1.06]),
        (Ball, Gloss, body, [0.62, 0.76, 0.0], [1.2, 0.4, 1.04]),
        (Ball, Gloss, body, [-0.82, 0.76, 0.0], [1.0, 0.4, 1.04]),
        (Cube, Gloss, body, [0.05, 0.9, 0.0], [1.45, 0.3, 1.0]),
        (Cube, Gloss, roof, [0.05, 1.12, 0.0], [1.3, 0.12, 0.98]),
        (Cube, Cloth, roof, [0.05, 1.2, 0.0], [1.2, 0.06, 0.86]),
        (Cube, Glass, 0xa8dcec, [0.78, 1.04, 0.0], [0.46, 0.3, 0.9]),
        (Cube, Glass, 0xa8dcec, [-0.68, 1.04, 0.0], [0.42, 0.3, 0.88]),
        (Cube, Glass, 0xa8dcec, [0.05, 1.03, 0.5], [0.9, 0.28, 0.04]),
        (Cube, Glass, 0xa8dcec, [0.05, 1.03, -0.5], [0.9, 0.28, 0.04]),
        (Cube, Metal, 0xd7dde2, [1.29, 0.44, 0.0], [0.12, 0.16, 1.04]),
        (Cube, Metal, 0xd7dde2, [-1.29, 0.44, 0.0], [0.12, 0.16, 1.04]),
        (Cube, Metal, 0x9aa3ab, [1.285, 0.66, 0.0], [0.06, 0.14, 0.5]),
        (Ball, Glow, 0xfff3cf, [1.27, 0.68, 0.36], [0.14, 0.14, 0.18]),
        (Ball, Glow, 0xfff3cf, [1.27, 0.68, -0.36], [0.14, 0.14, 0.18]),
        (Ball, Glow, 0xff4030, [-1.28, 0.7, 0.38], [0.1, 0.12, 0.2]),
        (Ball, Glow, 0xff4030, [-1.28, 0.7, -0.38], [0.1, 0.12, 0.2]),
        (Cube, Glow, 0xfff0b0, [0.05, 1.3, 0.0], [0.44, 0.12, 0.2]),
        (Cube, Gloss, 0xf5e6c8, [1.3, 0.35, 0.0], [0.03, 0.12, 0.36]),
        (Cube, Gloss, body, [0.6, 1.0, 0.58], [0.16, 0.1, 0.14]),
        (Cube, Gloss, body, [0.6, 1.0, -0.58], [0.16, 0.1, 0.14]),
    ]);
    for (wx, wz) in [(0.82f32, 0.52f32), (0.82, -0.52), (-0.82, 0.52), (-0.82, -0.52)] {
        wheel(c, art, mats, root, Vec3::new(wx, 0.3, wz), 0.3, 0xd7dde2);
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_bird(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, bird: Bird, body: u32, wing_col: u32) {
    let at = Vec3::new(bird.cx + bird.rx * bird.phase.cos(), bird.height, bird.cz + bird.rz * bird.phase.sin());
    let e = c.spawn((Transform::from_translation(at), Visibility::default(), bird)).id();
    build(c, art, mats, e, &[
        (Ball, Cloth, body, [0.0, 0.0, 0.0], [0.26, 0.2, 0.46]),
        (Ball, Cloth, body, [0.0, 0.07, 0.22], [0.19, 0.18, 0.18]),
        (Cube, Gloss, 0xf2b134, [0.0, 0.05, 0.33], [0.07, 0.06, 0.14]),
        (Cube, Cloth, body, [0.0, 0.03, -0.3], [0.2, 0.04, 0.28]),
        (Ball, Gloss, 0x101010, [0.06, 0.1, 0.28], [0.04, 0.04, 0.04]),
        (Ball, Gloss, 0x101010, [-0.06, 0.1, 0.28], [0.04, 0.04, 0.04]),
    ]);
    for side in [-1.0f32, 1.0] {
        let wing = c.spawn((Transform::from_translation(Vec3::new(side * 0.1, 0.06, 0.0)), Visibility::default(), Wing { side })).id();
        build(c, art, mats, wing, &[
            (Cube, Cloth, wing_col, [side * 0.24, 0.0, -0.02], [0.44, 0.035, 0.3]),
            (Ball, Cloth, wing_col, [side * 0.46, 0.0, -0.06], [0.16, 0.05, 0.22]),
        ]);
        c.entity(e).add_child(wing);
    }
    c.entity(root).add_child(e);
}

// ---------------------------------------------------------------------------------------------
// Actors
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Wear {
    Chef,
    Turban(u32),
    Bun,
    Cap(u32),
    Hair,
}

#[derive(Clone, Copy)]
struct Look {
    shirt: u32,
    accent: u32,
    pants: u32,
    skin: u32,
    hair: u32,
    wear: Wear,
}

fn limb(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, parent: Entity, kind: RigKind, base: Vec3, seed: f32, parts: &[Part]) -> Entity {
    let mut tf = Transform::from_translation(base);
    if matches!(kind, RigKind::Angry | RigKind::Coin) {
        tf.scale = Vec3::ZERO;
    }
    let e = c.spawn((tf, Visibility::default(), Rig { kind, base, seed })).id();
    build(c, art, mats, e, parts);
    c.entity(parent).add_child(e);
    e
}

fn humanoid(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, seed: f32, look: Look) {
    let Look { shirt, accent, pants, skin, hair, wear } = look;

    // ---------------- Torso / hips (pivot at hip height) ----------------
    let mut bp: Vec<Part> = vec![
        (Ball, Cloth, pants, [0.0, 0.0, 0.0], [0.46, 0.34, 0.38]),
        (Capsule, Cloth, shirt, [0.0, 0.32, 0.0], [0.5, 0.29, 0.4]),
        (Ring, Cloth, accent, [0.0, 0.585, 0.0], [0.38, 0.5, 0.38]),
    ];
    if matches!(wear, Wear::Chef) {
        bp.push((Cube, Cloth, accent, [0.0, 0.2, 0.19], [0.36, 0.46, 0.05]));
        bp.push((Cube, Cloth, 0xf7e2b8, [-0.08, 0.12, 0.22], [0.12, 0.1, 0.02]));
        bp.push((Ball, Gold, 0xffc83d, [-0.1, 0.47, 0.2], [0.05, 0.05, 0.03]));
        bp.push((Ball, Gold, 0xffc83d, [0.1, 0.47, 0.2], [0.05, 0.05, 0.03]));
        bp.push((Ball, Cloth, accent, [0.0, 0.54, 0.15], [0.22, 0.12, 0.1]));
    } else {
        bp.push((Spike, Cloth, shirt, [0.0, 0.04, 0.0], [0.58, 0.34, 0.46]));
        bp.push((Ball, Gold, 0xffc83d, [0.0, 0.45, 0.2], [0.055, 0.055, 0.03]));
        bp.push((Ball, Gold, 0xffc83d, [0.0, 0.35, 0.2], [0.055, 0.055, 0.03]));
        bp.push((Ball, Gold, 0xffc83d, [0.0, 0.25, 0.2], [0.055, 0.055, 0.03]));
        bp.push((Cube, Cloth, accent, [0.0, 0.1, 0.17], [0.5, 0.07, 0.4]));
    }
    limb(c, art, mats, root, RigKind::Body, Vec3::new(0.0, 0.82, 0.0), seed, &bp);

    // ---------------- Head ----------------
    let mut hp: Vec<Part> = vec![
        (Capsule, Skin, skin, [0.0, 0.0, 0.0], [0.18, 0.07, 0.18]),
        (Ball, Skin, skin, [0.0, 0.21, 0.0], [0.44, 0.48, 0.44]),
        (Ball, Skin, skin, [0.0, 0.09, 0.02], [0.32, 0.22, 0.32]),
        (Ball, Skin, skin, [-0.22, 0.2, 0.0], [0.09, 0.13, 0.08]),
        (Ball, Skin, skin, [0.22, 0.2, 0.0], [0.09, 0.13, 0.08]),
        (Ball, Gloss, 0xffffff, [-0.09, 0.24, 0.19], [0.1, 0.09, 0.06]),
        (Ball, Gloss, 0xffffff, [0.09, 0.24, 0.19], [0.1, 0.09, 0.06]),
        (Ball, Gloss, 0x201812, [-0.09, 0.24, 0.215], [0.05, 0.06, 0.03]),
        (Ball, Gloss, 0x201812, [0.09, 0.24, 0.215], [0.05, 0.06, 0.03]),
        (Cube, Matte, hair, [-0.09, 0.305, 0.195], [0.11, 0.026, 0.04]),
        (Cube, Matte, hair, [0.09, 0.305, 0.195], [0.11, 0.026, 0.04]),
        (Ball, Skin, skin, [0.0, 0.19, 0.22], [0.075, 0.1, 0.09]),
        (Ball, Matte, hair, [-0.065, 0.125, 0.2], [0.14, 0.05, 0.06]),
        (Ball, Matte, hair, [0.065, 0.125, 0.2], [0.14, 0.05, 0.06]),
        (Ball, Matte, 0x7a2e24, [0.0, 0.085, 0.195], [0.085, 0.03, 0.035]),
    ];
    match wear {
        Wear::Chef => {
            hp.push((Ball, Cloth, 0xffffff, [0.0, 0.45, 0.0], [0.46, 0.26, 0.46]));
            hp.push((Disc, Gloss, 0xffffff, [0.0, 0.5, 0.0], [0.44, 0.16, 0.44]));
            hp.push((Cube, Gloss, accent, [0.0, 0.5, 0.215], [0.2, 0.1, 0.02]));
            hp.push((Ball, Cloth, 0xffffff, [0.0, 0.63, 0.0], [0.58, 0.3, 0.58]));
            hp.push((Ball, Cloth, 0xffffff, [-0.17, 0.62, 0.08], [0.32, 0.26, 0.32]));
            hp.push((Ball, Cloth, 0xffffff, [0.17, 0.62, -0.06], [0.32, 0.26, 0.32]));
            hp.push((Ball, Cloth, 0xffffff, [0.03, 0.64, 0.16], [0.32, 0.25, 0.32]));
        }
        Wear::Turban(col) => {
            hp.push((Ball, Matte, hair, [0.0, 0.34, -0.04], [0.46, 0.28, 0.46]));
            hp.push((Ball, Cloth, col, [0.0, 0.44, -0.01], [0.54, 0.36, 0.52]));
            hp.push((Ring, Cloth, col, [0.0, 0.42, 0.0], [0.52, 0.5, 0.5]));
            hp.push((Ring, Cloth, col, [0.0, 0.5, 0.0], [0.38, 0.45, 0.38]));
            hp.push((Ball, Gold, 0xffc83d, [0.0, 0.52, 0.16], [0.12, 0.12, 0.08]));
            hp.push((Ball, Gloss, 0xe84a7a, [0.0, 0.52, 0.2], [0.06, 0.06, 0.04]));
        }
        Wear::Bun => {
            hp.push((Ball, Matte, hair, [0.0, 0.34, -0.03], [0.48, 0.3, 0.48]));
            hp.push((Ball, Matte, hair, [0.0, 0.5, -0.14], [0.24, 0.24, 0.24]));
            hp.push((Ring, Gold, 0xffc83d, [0.0, 0.34, -0.02], [0.46, 0.3, 0.48]));
            hp.push((Ball, Gloss, 0xc0392b, [0.0, 0.305, 0.21], [0.055, 0.055, 0.03]));
            hp.push((Ball, Gold, 0xffc83d, [-0.235, 0.12, 0.0], [0.07, 0.11, 0.07]));
            hp.push((Ball, Gold, 0xffc83d, [0.235, 0.12, 0.0], [0.07, 0.11, 0.07]));
        }
        Wear::Cap(col) => {
            hp.push((Ball, Matte, hair, [0.0, 0.34, -0.04], [0.47, 0.28, 0.47]));
            hp.push((Ball, Cloth, col, [0.0, 0.44, 0.0], [0.5, 0.26, 0.5]));
            hp.push((Cube, Cloth, col, [0.0, 0.42, 0.24], [0.36, 0.05, 0.26]));
            hp.push((Ball, Cloth, col, [0.0, 0.55, 0.0], [0.1, 0.07, 0.1]));
        }
        Wear::Hair => {
            hp.push((Ball, Matte, hair, [0.0, 0.35, -0.03], [0.48, 0.3, 0.48]));
            hp.push((Ball, Matte, hair, [-0.16, 0.33, 0.12], [0.24, 0.2, 0.26]));
            hp.push((Ball, Matte, hair, [0.16, 0.33, 0.12], [0.24, 0.2, 0.26]));
        }
    }
    limb(c, art, mats, root, RigKind::Head, Vec3::new(0.0, 1.4, 0.0), seed, &hp);

    // ---------------- Arms ----------------
    for (side, kind, x) in [(-1.0f32, RigKind::ArmL, -0.32f32), (1.0, RigKind::ArmR, 0.32)] {
        let mut ap: Vec<Part> = vec![
            (Ball, Cloth, shirt, [0.0, 0.0, 0.0], [0.22, 0.22, 0.22]),
            (Capsule, Cloth, shirt, [0.0, -0.17, 0.0], [0.19, 0.13, 0.2]),
            (Disc, Gloss, accent, [0.0, -0.31, 0.0], [0.18, 0.05, 0.19]),
            (Capsule, Skin, skin, [0.0, -0.44, 0.0], [0.13, 0.11, 0.13]),
            (Ball, Skin, skin, [0.0, -0.6, 0.0], [0.16, 0.16, 0.16]),
        ];
        if side > 0.0 {
            ap.push((Ring, Gold, 0xffc83d, [0.0, -0.51, 0.0], [0.17, 0.3, 0.17]));
        }
        limb(c, art, mats, root, kind, Vec3::new(x, 1.24, 0.0), seed, &ap);
    }

    // ---------------- Legs ----------------
    let lp: [Part; 4] = [
        (Capsule, Cloth, pants, [0.0, -0.17, 0.0], [0.22, 0.15, 0.24]),
        (Capsule, Cloth, pants, [0.0, -0.46, 0.0], [0.19, 0.16, 0.21]),
        (Ball, Gloss, 0x2a211c, [0.0, -0.72, 0.06], [0.21, 0.17, 0.36]),
        (Cube, Matte, 0x1a1512, [0.0, -0.785, 0.06], [0.2, 0.035, 0.36]),
    ];
    limb(c, art, mats, root, RigKind::LegL, Vec3::new(-0.13, 0.82, 0.0), seed, &lp);
    limb(c, art, mats, root, RigKind::LegR, Vec3::new(0.13, 0.82, 0.0), seed, &lp);

    // ---------------- Emotes ----------------
    limb(c, art, mats, root, RigKind::Angry, Vec3::new(0.36, 2.0, 0.05), seed, &ANGRY_PARTS);
    limb(c, art, mats, root, RigKind::Coin, Vec3::new(0.0, 2.2, 0.0), seed, &EMOTE_COIN);
}

fn dress_actors(
    mut c: Commands,
    mut art: ResMut<Art>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    players: Query<Entity, Added<Player>>,
    customers: Query<(Entity, &Customer), Added<Customer>>,
    staff: Query<(Entity, &Staff), Added<Staff>>,
) {
    // Hired employees: purple shirt and orange apron; the cashier has a hair bun, the helper a cap.
    for (e, member) in &staff {
        c.entity(e).insert((Transform::default(), Visibility::default(), Actor));
        let look = if member.role == 0 {
            Look { shirt: 0x9b7be0, accent: 0xffa21f, pants: 0x2a1f45, skin: 0xc98a5c, hair: 0x2a1a16, wear: Wear::Bun }
        } else {
            Look { shirt: 0x8f6fd8, accent: 0xffa21f, pants: 0x2a1f45, skin: 0x8a5538, hair: 0x2a1a16, wear: Wear::Cap(0xffa21f) }
        };
        humanoid(&mut c, &mut art, &mut mats, e, 0.7 + member.role as f32 * 1.9, look);
        if member.role == 1 {
            // Steel tray with a vada pav, shown only while the helper carries an order.
            let tray = c.spawn((
                Transform::from_translation(TRAY_POS),
                Visibility::Hidden,
                HelperTray,
                Rig { kind: RigKind::Tray, base: TRAY_POS, seed: 1.3 },
            )).id();
            build(&mut c, &mut art, &mut mats, tray, &TRAY_PARTS);
            let food = c.spawn((Transform::from_scale(Vec3::splat(0.8)), Visibility::default())).id();
            build(&mut c, &mut art, &mut mats, food, &VADA_PAV_PARTS);
            c.entity(tray).add_child(food);
            c.entity(e).add_child(tray);
        }
    }
    for e in &players {
        c.entity(e).insert((Transform::default(), Visibility::default(), Actor));
        humanoid(&mut c, &mut art, &mut mats, e, 0.0, Look {
            shirt: 0xf6f1e6,
            accent: 0xf4791f,
            pants: 0x33406b,
            skin: 0xc68a5e,
            hair: 0x241a16,
            wear: Wear::Chef,
        });
        let stack = c.spawn((
            Transform::from_translation(TRAY_POS),
            Visibility::default(),
            Stack { shown: None },
            Rig { kind: RigKind::Tray, base: TRAY_POS, seed: 0.0 },
        )).id();
        c.entity(e).add_child(stack);
    }
    for (e, customer) in &customers {
        let t = customer.ticket;
        let shirt = [0x2e86c1u32, 0x8e44ad, 0x27ae60, 0xc0392b, 0xd4ac0d, 0xe67e22, 0x16a085, 0xc2185b][t as usize % 8];
        let pants = [0xe8e2d4u32, 0x2d3a55, 0x4a3b2c, 0xf0ead8][(t / 3) as usize % 4];
        let skin = [0xc68a5eu32, 0xb07a4f, 0xd39a6b, 0x9a6b45][(t / 2) as usize % 4];
        let hair = [0x1e1512u32, 0x2e2018, 0x3d2c1f, 0x1a1a1c][(t / 5) as usize % 4];
        let accent = [0xf2c230u32, 0xf5f0e6, 0xd94f2a, 0x3f8f3a][(t / 7) as usize % 4];
        let wear = match t % 4 {
            0 => Wear::Turban([0xf4791f, 0xf2f2f2, 0xd94f5a, 0x2e86c1][(t / 4) as usize % 4]),
            1 => Wear::Bun,
            2 => Wear::Cap([0x2e86c1, 0x27ae60, 0xc0392b][(t / 4) as usize % 3]),
            _ => Wear::Hair,
        };
        let seed = (t as f32 * 1.37) % TAU;
        c.entity(e).insert((Transform::from_translation(Vec3::new(-10.0, 0.0, 8.0)), Visibility::default(), Actor));
        humanoid(&mut c, &mut art, &mut mats, e, seed, Look { shirt, accent, pants, skin, hair, wear });
    }
}

// ---------------------------------------------------------------------------------------------
// Stacks of carried / displayed items
// ---------------------------------------------------------------------------------------------

fn cash_bundle(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, parent: Entity, at: Vec3) {
    let e = c.spawn((Transform::from_translation(at), Visibility::default())).id();
    let mut parts: Vec<Part> = Vec::new();
    for i in 0..5 {
        let col = if i % 2 == 0 { 0x4d9e63 } else { 0x5bb073 };
        parts.push((Cube, Gloss, col, [0.0, 0.014 + i as f32 * 0.024, 0.0], [0.34, 0.026, 0.22]));
    }
    parts.push((Cube, Matte, 0xf5e6c8, [0.0, 0.072, 0.0], [0.09, 0.128, 0.23]));
    parts.push((Ball, Gold, 0xffc83d, [0.0, 0.14, 0.0], [0.08, 0.035, 0.08]));
    build(c, art, mats, e, &parts);
    c.entity(parent).add_child(e);
}

/// Rebuilds a pile of items only when its contents change.
fn update_stacks(
    mut c: Commands,
    mut art: ResMut<Art>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    data: Res<SaveData>,
    player: Query<&Player>,
    mut stacks: Query<(Entity, &mut Stack, Option<&Display>)>,
) {
    let Ok(p) = player.single() else { return };
    for (e, mut stack, display) in &mut stacks {
        let want = match display {
            None => (p.item, p.count),
            Some(Display::Raw) => (Item::Raw, data.raw),
            Some(Display::Ready) => (Item::Food, data.ready),
            // Each bundle stands for a small stack of notes.
            Some(Display::Cash) => (Item::Food, data.cash_pile.div_ceil(20).min(12) as u32),
        };
        if stack.shown == Some(want) {
            continue;
        }
        stack.shown = Some(want);
        c.entity(e).despawn_related::<Children>();
        if want.1 == 0 {
            continue;
        }
        // Steel tray or plate under the pile.
        match display {
            Some(Display::Cash) => {}
            _ => {
                let tray = c.spawn((Transform::default(), Visibility::default())).id();
                build(&mut c, &mut art, &mut mats, tray, &TRAY_PARTS);
                c.entity(e).add_child(tray);
            }
        }
        let dy = if want.0 == Item::Food { 0.19 } else { 0.15 };
        for i in 0..want.1 {
            let i = i as f32;
            let k = i % 4.0;
            let layer = (i / 4.0).floor();
            if let Some(Display::Cash) = display {
                let x = if k % 2.0 == 0.0 { -0.19 } else { 0.19 };
                let z = if k < 2.0 { -0.08 } else { 0.12 };
                cash_bundle(&mut c, &mut art, &mut mats, e, Vec3::new(x, 0.02 + layer * 0.15, z));
            } else {
                let x = if k % 2.0 == 0.0 { -0.15 } else { 0.15 };
                let z = if k < 2.0 { -0.1 } else { 0.12 };
                let at = Vec3::new(x, 0.035 + layer * dy, z);
                let item = c.spawn((Transform::from_translation(at).with_scale(Vec3::splat(0.6)), Visibility::default())).id();
                c.entity(e).add_child(item);
                let parts: &[Part] = if want.0 == Item::Food { &VADA_PAV_PARTS } else { &RAW_PARTS };
                build(&mut c, &mut art, &mut mats, item, parts);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Animation systems
// ---------------------------------------------------------------------------------------------

fn animate_actors(
    time: Res<Time>,
    mut actors: Query<(&Pos, &Facing, Option<&Player>, Option<&Customer>, Option<&Staff>, &mut Transform, &Children), (With<Actor>, Without<Rig>)>,
    mut rigs: Query<(&Rig, &mut Transform), Without<Actor>>,
) {
    let now = time.elapsed_secs();
    for (pos, facing, player, customer, staff, mut t, children) in &mut actors {
        let target = Vec3::new(pos.0.x, 0.0, pos.0.y);
        let walking = t.translation.distance_squared(target) > 1e-6;
        t.translation = target;
        if facing.0 != Vec2::ZERO {
            t.rotation = Quat::from_rotation_y(facing.0.x.atan2(facing.0.y));
        }
        let carrying = player.map(|p| p.count > 0).unwrap_or(false) || staff.map(|s| s.holding).unwrap_or(false);
        let eating = customer.map(|c| matches!(c.state, crate::game::State::Eating(_))).unwrap_or(false);
        let happy = customer.map(|c| c.happy).unwrap_or(false);
        let angry = customer.map(|c| matches!(c.state, crate::game::State::Queued) && c.patience < 12.0).unwrap_or(false);

        for child in children {
            let Ok((rig, mut rt)) = rigs.get_mut(*child) else { continue };
            let phase = now * 9.5 + rig.seed;
            let step = if walking { (phase * 2.0).sin().abs() } else { 0.0 };
            let bob = if walking { step * 0.05 } else { (now * 1.9 + rig.seed).sin() * 0.012 };
            match rig.kind {
                RigKind::Body => {
                    rt.translation = rig.base + Vec3::new(0.0, bob, 0.0);
                    let lean = if eating { 0.16 } else if walking { 0.07 } else { 0.0 };
                    rt.rotation = Quat::from_rotation_x(lean);
                }
                RigKind::Head => {
                    let nod = (now * 1.4 + rig.seed * 1.3).sin() * 0.035;
                    let look = (now * 0.7 + rig.seed * 2.1).sin() * 0.16;
                    let eat = if eating { 0.22 + 0.08 * (now * 7.0 + rig.seed).sin() } else { 0.0 };
                    let cheer = if happy { 0.08 * (now * 9.0).sin() } else { 0.0 };
                    rt.translation = rig.base + Vec3::new(0.0, bob, 0.0);
                    rt.rotation = Quat::from_euler(EulerRot::XYZ, nod + eat, look, cheer);
                }
                RigKind::ArmL | RigKind::ArmR => {
                    let side = if rig.kind == RigKind::ArmL { -1.0 } else { 1.0 };
                    let (rx, rz) = if carrying {
                        (-1.15 + 0.025 * (now * 2.2).sin(), -side * 0.1)
                    } else if eating {
                        if side > 0.0 {
                            (-1.45 + 0.32 * (now * 6.5 + rig.seed).sin(), -0.5)
                        } else {
                            (-0.55, 0.3)
                        }
                    } else if happy && side > 0.0 {
                        (-2.3 + 0.06 * (now * 10.0).sin(), -0.2 + 0.45 * (now * 9.0).sin())
                    } else if walking {
                        (0.58 * (phase + if side < 0.0 { PI } else { 0.0 }).sin(), -side * 0.1)
                    } else {
                        (0.05 * (now * 1.8 + rig.seed + side).sin(), -side * 0.12)
                    };
                    rt.translation = rig.base + Vec3::new(0.0, bob, 0.0);
                    rt.rotation = Quat::from_euler(EulerRot::XYZ, rx, 0.0, rz);
                }
                RigKind::LegL | RigKind::LegR => {
                    let side = if rig.kind == RigKind::LegL { 1.0 } else { -1.0 };
                    let rx = if walking { 0.55 * (phase + if side < 0.0 { PI } else { 0.0 }).sin() } else { 0.0 };
                    let y = if walking { rig.base.y + (step * 0.03 - 0.01) } else { rig.base.y };
                    rt.translation = Vec3::new(rig.base.x, y, rig.base.z);
                    rt.rotation = Quat::from_rotation_x(rx);
                }
                RigKind::Tray => {
                    let sway = if walking { 0.05 * (phase * 2.0).sin() } else { 0.015 * (now * 1.9 + rig.seed).sin() };
                    rt.translation = rig.base + Vec3::new(if walking { sway * 0.5 } else { 0.0 }, bob, 0.0);
                    rt.rotation = Quat::from_euler(EulerRot::XYZ, -sway * 0.5, 0.0, sway);
                }
                RigKind::Angry => {
                    if angry && !happy {
                        let pulse = 1.0 + 0.18 * (now * 12.0).sin();
                        rt.translation = rig.base + Vec3::new(0.0, 0.05 * (now * 8.0).sin(), 0.0);
                        rt.scale = Vec3::splat(pulse);
                        rt.rotation = Quat::from_rotation_z(0.2 * (now * 9.0).sin());
                    } else {
                        rt.scale = Vec3::ZERO;
                    }
                }
                RigKind::Coin => {
                    if happy {
                        let bounce = 0.08 * (now * 5.0 + rig.seed).sin().abs();
                        rt.translation = rig.base + Vec3::new(0.0, bounce, 0.0);
                        rt.rotation = Quat::from_rotation_y(now * 5.0 + rig.seed);
                        rt.scale = Vec3::splat(1.0);
                    } else {
                        rt.scale = Vec3::ZERO;
                    }
                }
            }
        }
    }
}

fn helper_trays(staff: Query<(&Staff, &Children)>, mut trays: Query<&mut Visibility, With<HelperTray>>) {
    for (s, children) in &staff {
        for child in children {
            if let Ok(mut v) = trays.get_mut(*child) {
                *v = if s.holding { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
    }
}

fn animate_fires(
    time: Res<Time>,
    data: Res<SaveData>,
    mut flames: Query<(&Flame, &mut Transform)>,
    mut lights: Query<(&FlickerLight, &mut PointLight)>,
) {
    let now = time.elapsed_secs();
    let active = data.raw > 0 && data.ready < TRAY_LIMIT;
    for (f, mut t) in &mut flames {
        let w = (now * 13.0 + f.phase).sin();
        let w2 = (now * 21.0 + f.phase * 2.3).sin();
        t.translation = f.base + Vec3::new(0.02 * w2, 0.03 * w, 0.02 * w2);
        t.rotation = Quat::from_rotation_y(now * 3.0 + f.phase);
        t.scale = if active { Vec3::new(1.0 + 0.15 * w, 0.85 + 0.35 * w2, 1.0 + 0.15 * w) } else { Vec3::ZERO };
    }
    for (l, mut light) in &mut lights {
        let base = if l.active_only && !active { 0.0 } else { l.base };
        let flicker = 1.0 + l.amp * (now * l.speed + l.phase).sin() + 0.45 * l.amp * (now * l.speed * 2.37 + l.phase * 1.7).sin();
        light.intensity = base * flicker;
    }
}

fn animate_sway(time: Res<Time>, mut q: Query<(&Sway, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (s, mut t) in &mut q {
        let a = now * s.speed + s.phase;
        t.rotation = Quat::from_euler(EulerRot::XYZ, s.amp * a.sin(), 0.0, s.amp * 0.7 * (a * 0.83 + 0.6).sin());
    }
}

fn animate_fan(time: Res<Time>, mut q: Query<(&FanBlade, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (b, mut t) in &mut q {
        t.rotation = Quat::from_rotation_y(now * b.0);
    }
}

fn animate_traffic(
    time: Res<Time>,
    mut cars: Query<(&Vehicle, &mut Transform, &Children), Without<Wheel>>,
    mut wheels: Query<(&mut Wheel, &mut Transform), Without<Vehicle>>,
) {
    let dt = time.delta_secs().min(0.1);
    for (v, mut t, children) in &mut cars {
        t.translation.x += v.speed * v.dir * dt;
        if v.dir > 0.0 && t.translation.x > 18.0 {
            t.translation.x = -18.0;
        }
        if v.dir < 0.0 && t.translation.x < -18.0 {
            t.translation.x = 18.0;
        }
        for child in children {
            if let Ok((mut w, mut wt)) = wheels.get_mut(*child) {
                w.angle += v.speed * dt / w.radius;
                wt.rotation = Quat::from_rotation_z(-w.angle);
            }
        }
    }
}

fn animate_birds(
    time: Res<Time>,
    mut birds: Query<(&Bird, &mut Transform, &Children), Without<Wing>>,
    mut wings: Query<(&Wing, &mut Transform), Without<Bird>>,
) {
    let now = time.elapsed_secs();
    for (b, mut t, children) in &mut birds {
        let a = now * b.speed + b.phase;
        t.translation = Vec3::new(b.cx + b.rx * a.cos(), b.height + 0.3 * (now * 1.7 + b.phase * 2.0).sin(), b.cz + b.rz * a.sin());
        let dir = Vec3::new(-b.rx * a.sin(), 0.0, b.rz * a.cos());
        if dir.length_squared() > 1e-6 {
            t.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z));
        }
        let flap = 0.18 + 0.62 * (now * 11.0 + b.phase * 3.0).sin();
        for child in children {
            if let Ok((w, mut wt)) = wings.get_mut(*child) {
                wt.rotation = Quat::from_rotation_z(w.side * flap);
            }
        }
    }
}

fn effects(
    time: Res<Time>,
    cooking: Res<Cooking>,
    data: Res<SaveData>,
    quality: Res<Realistic>,
    mut fills: Query<&mut Transform, (With<BarFill>, Without<Particle>)>,
    mut parts: Query<(&Particle, &mut Transform), Without<BarFill>>,
) {
    let now = time.elapsed_secs();
    let active = data.raw > 0 && data.ready < TRAY_LIMIT;
    let prog = if active { cooking.0.clamp(0.0, 1.0) } else { 0.0 };
    for mut t in &mut fills {
        let w = 2.26 * prog;
        t.scale = Vec3::new(w.max(0.0001), 0.22, 0.04);
        t.translation.x = -1.13 + w * 0.5;
    }
    for (p, mut t) in &mut parts {
        match p.kind {
            ParticleKind::Smoke => {
                let age = (now * 0.55 + p.phase).fract();
                let env = (age * PI).sin();
                t.translation = Vec3::new(
                    -0.58 + (age * 5.0 + p.phase * 9.0).sin() * 0.35,
                    1.18 + age * 2.3,
                    STOVE.y - 0.05 + (age * 4.0 + p.phase * 5.0).cos() * 0.25,
                );
                t.scale = Vec3::splat(if active { (0.24 + 0.42 * age) * env } else { 0.0 });
                t.rotation = Quat::from_rotation_y(age * 2.0 + p.phase * 6.0);
            }
            ParticleKind::Steam => {
                let age = (now * 0.9 + p.phase).fract();
                let env = (age * PI).sin();
                t.translation = Vec3::new(-0.58 + (p.phase - 0.5) * 0.65, 1.08 + age * 1.3, STOVE.y - 0.05 + (p.phase * 5.0).sin() * 0.3);
                t.scale = Vec3::splat(if active { 0.2 * env } else { 0.0 });
            }
            ParticleKind::Spark => {
                let age = (now * 1.3 + p.phase).fract();
                let x = -0.58 + (p.phase - 0.5) * 0.8 + (p.phase * 13.0).sin() * 0.08;
                let z = STOVE.y - 0.05 + (p.phase * 7.0).cos() * 0.35;
                t.translation = Vec3::new(x, 1.12 + 1.5 * age * (1.0 - age) + age * 0.25, z);
                t.scale = Vec3::splat(if active && quality.0 { 0.085 * (1.0 - age) } else { 0.0 });
            }
            ParticleKind::Fry => {
                let a = p.phase * TAU + 0.5;
                t.translation = Vec3::new(
                    -0.58 + a.cos() * 0.26,
                    1.075 + 0.012 * (now * 15.0 + p.phase * 8.0).sin(),
                    STOVE.y - 0.05 + a.sin() * 0.26,
                );
                t.scale = Vec3::splat(if active { 0.21 + 0.015 * (now * 12.0 + p.phase * 5.0).sin() } else { 0.0 });
                t.rotation = Quat::from_rotation_y(now * 0.8 + p.phase * 3.0);
            }
            ParticleKind::Orbit => {
                let show = data.cash_pile > 0 && quality.0;
                let a = now * 1.7 + p.phase * TAU;
                t.translation = Vec3::new(CASH.x + a.cos() * 0.68, 1.82 + 0.12 * (now * 2.4 + p.phase * 9.0).sin(), CASH.y + a.sin() * 0.68);
                t.rotation = Quat::from_rotation_y(-a + FRAC_PI_2);
                t.scale = Vec3::splat(if show { 0.62 } else { 0.0 });
            }
        }
    }
}

fn apply_quality(
    q: Res<Realistic>,
    mut sun: Query<&mut DirectionalLight>,
    mut ambient: ResMut<AmbientLight>,
    mut cam: Query<(&mut Msaa, &mut Tonemapping), With<Camera3d>>,
) {
    for mut l in &mut sun {
        l.shadows_enabled = q.0;
    }
    ambient.brightness = if q.0 { 430.0 } else { 380.0 };
    if let Ok((mut msaa, mut tone)) = cam.single_mut() {
        *msaa = if q.0 { Msaa::Sample4 } else { Msaa::Off };
        *tone = if q.0 { Tonemapping::TonyMcMapface } else { Tonemapping::None };
    }
}

fn follow(time: Res<Time>, player: Query<&Pos, With<Player>>, mut cam: Query<&mut Transform, With<Camera3d>>) {
    let (Ok(p), Ok(mut t)) = (player.single(), cam.single_mut()) else { return };
    let target = Vec3::new(p.0.x * 0.6, 0.0, p.0.y * 0.5) + CAM_OFFSET;
    t.translation = t.translation.lerp(target, 1.0 - (-5.0 * time.delta_secs()).exp());
}

pub struct ViewPlugin;
impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(118, 190, 235)))
            .init_resource::<Art>()
            .init_resource::<Realistic>()
            .add_systems(Startup, scenery)
            .add_systems(
                Update,
                (
                    dress_actors,
                    animate_actors,
                    helper_trays,
                    update_stacks,
                    animate_fires,
                    animate_sway,
                    animate_fan,
                    animate_traffic,
                    animate_birds,
                    effects,
                    follow,
                )
                    .chain(),
            )
            .add_systems(Update, apply_quality.run_if(resource_changed::<Realistic>));
    }
}
