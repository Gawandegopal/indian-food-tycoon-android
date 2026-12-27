//! Procedural low-poly art: every model is built from a few shared meshes and materials.
use crate::{economy::SaveData, game::*};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, render::{camera::ScalingMode, mesh::VertexAttributeValues}};
use std::collections::HashMap;

const CAM_OFFSET: Vec3 = Vec3::new(9.0, 14.0, 14.0);

#[derive(Clone, Copy)]
pub enum Shape { Cube, Ball, Disc, Pill, Torso, Bun }

#[derive(Resource, Default)]
pub struct Art { shapes: Vec<Handle<Mesh>>, colors: HashMap<u32, Handle<StandardMaterial>> }

impl Art {
    /// A unit shape scaled to `size`; materials are cached by 0xRRGGBB colour.
    fn part(&mut self, mats: &mut Assets<StandardMaterial>, shape: Shape, color: u32, at: Vec3, size: Vec3) -> impl Bundle {
        let m = self.colors.entry(color).or_insert_with(|| mats.add(StandardMaterial {
            base_color: Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, color as u8),
            perceptual_roughness: 0.9,
            reflectance: 0.2,
            ..default()
        }));
        (Mesh3d(self.shapes[shape as usize].clone()), MeshMaterial3d(m.clone()), Transform::from_translation(at).with_scale(size))
    }
}

use Shape::{Ball, Bun, Cube, Disc, Pill, Torso};
type Part = (Shape, u32, [f32; 3], [f32; 3]);

fn build(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, parts: &[Part]) {
    for &(s, col, at, size) in parts {
        let child = c.spawn(art.part(mats, s, col, at.into(), size.into())).id();
        c.entity(root).add_child(child);
    }
}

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

const VADA_PAV_PARTS: [Part; 14] = [
    // Bottom pav: white crumb on a browned base.
    (Bun, 0xd89a48, [0.0, 0.035, 0.0], [0.5, 0.07, 0.46]),
    (Bun, 0xfff0cf, [0.0, 0.08, 0.0], [0.52, 0.11, 0.48]),
    // Red garlic chutney spilling over the edge.
    (Bun, 0xd9481c, [0.0, 0.135, 0.0], [0.47, 0.04, 0.43]),
    (Ball, 0xc93a14, [0.2, 0.15, 0.12], [0.08, 0.04, 0.08]),
    (Ball, 0xe25a1e, [-0.19, 0.15, 0.15], [0.09, 0.04, 0.07]),
    (Ball, 0xc93a14, [0.02, 0.14, 0.21], [0.1, 0.04, 0.07]),
    // Crispy batata vada with bits of green chilli.
    (Ball, 0xe9a52c, [0.0, 0.21, 0.02], [0.43, 0.19, 0.39]),
    (Ball, 0xf4bc45, [-0.07, 0.24, 0.1], [0.2, 0.1, 0.19]),
    (Ball, 0x55702a, [0.06, 0.22, 0.205], [0.05, 0.035, 0.03]),
    (Ball, 0x55702a, [0.18, 0.24, 0.1], [0.035, 0.03, 0.035]),
    // Top pav: soft crumb under a glossy golden dome, set back to show the filling.
    (Bun, 0xfff0cf, [0.0, 0.32, -0.04], [0.5, 0.09, 0.45]),
    (Bun, 0xd9933f, [0.0, 0.365, -0.04], [0.52, 0.13, 0.47]),
    (Bun, 0xb8651f, [0.0, 0.405, -0.04], [0.4, 0.07, 0.36]),
    (Ball, 0xf7c36c, [-0.08, 0.437, 0.0], [0.11, 0.015, 0.08]),
];

/// The full serving plate shown on the counter.
const PLATE_PARTS: [Part; 14] = [
    (Disc, 0xd9d6d2, [0.0, 0.01, 0.0], [1.3, 0.02, 1.15]),
    (Disc, 0xfbfaf7, [0.0, 0.028, 0.0], [1.18, 0.02, 1.04]),
    // Green chillies.
    (Ball, 0x4f8a1e, [-0.4, 0.07, -0.02], [0.09, 0.08, 0.42]),
    (Ball, 0x3f7417, [-0.5, 0.065, 0.06], [0.08, 0.07, 0.36]),
    (Ball, 0x7a6a2a, [-0.4, 0.09, -0.22], [0.04, 0.04, 0.09]),
    // Extra chutney.
    (Ball, 0xd9481c, [-0.26, 0.05, 0.34], [0.24, 0.07, 0.18]),
    (Ball, 0xc93a14, [-0.14, 0.04, 0.38], [0.11, 0.05, 0.1]),
    // Onion rings.
    (Disc, 0x8e3a75, [0.42, 0.05, -0.12], [0.32, 0.02, 0.32]),
    (Disc, 0xf3e3ef, [0.42, 0.065, -0.12], [0.25, 0.02, 0.25]),
    (Disc, 0x8e3a75, [0.42, 0.075, -0.12], [0.16, 0.02, 0.16]),
    (Disc, 0xf3e3ef, [0.42, 0.085, -0.12], [0.1, 0.02, 0.1]),
    // Cucumber slice.
    (Disc, 0x2f6b25, [0.36, 0.07, 0.24], [0.32, 0.07, 0.32]),
    (Disc, 0xd4ecaa, [0.36, 0.11, 0.24], [0.26, 0.015, 0.26]),
    (Disc, 0xbfdd8c, [0.36, 0.12, 0.24], [0.11, 0.01, 0.11]),
];

const RAW_PARTS: [Part; 2] = [
    (Cube, 0xf3e2b8, [0.0, 0.08, 0.0], [0.45, 0.16, 0.35]),
    (Ball, 0x9b6a3c, [0.08, 0.2, 0.0], [0.22, 0.18, 0.2]),
];

#[derive(Component)]
struct Joint { owner: Entity, kind: Limb, side: f32 }
#[derive(Clone, Copy)]
enum Limb { Hip, Knee, Shoulder, Elbow }
/// Walk cycle state: `walk` fades between standing (0) and walking (1).
#[derive(Component, Default)]
struct Gait { phase: f32, walk: f32, carry: f32 }
/// Springy entrance for a newly added item.
#[derive(Component)]
struct Pop(f32);
#[derive(Component)]
struct Stack { shown: Option<(Item, u32)> }
#[derive(Component, Clone, Copy)]
enum Display { Raw, Ready, Cash }
#[derive(Component)]
struct ProgressBar;
/// The food in the helper's hands.
#[derive(Component)]
struct Tray;
#[derive(Component)]
struct Smoke(f32);

const SKIN: u32 = 0x35342f;

fn humanoid(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, shirt: u32, chef: bool) {
    figure(c, art, mats, root, shirt, chef, SKIN);
}

fn figure(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, shirt: u32, chef: bool, skin: u32) {
    let band = if chef { 0xffffff } else { shirt };
    c.entity(root).insert(Gait::default());
    build(c, art, mats, root, &[
        (Torso, shirt, [0.0, 1.03, 0.0], [0.56, 0.58, 0.4]),
        (Ball, shirt, [0.0, 1.3, 0.0], [0.56, 0.2, 0.4]),
        (Ball, skin, [0.0, 0.75, 0.0], [0.42, 0.26, 0.32]),
        (Ball, skin, [0.0, 1.68, 0.0], [0.58, 0.6, 0.56]),
        (Disc, band, [0.0, 1.8, 0.0], [0.585, 0.15, 0.565]),
    ]);
    if chef {
        build(c, art, mats, root, &[(Cube, 0xffffff, [0.0, 0.94, 0.215], [0.34, 0.4, 0.03])]);
    }
    for side in [-1.0f32, 1.0] {
        let joint = |c: &mut Commands, parent: Entity, kind: Limb, at: [f32; 3]| {
            let e = c.spawn((Transform::from_translation(at.into()), Visibility::default(), Joint { owner: root, kind, side })).id();
            c.entity(parent).add_child(e);
            e
        };
        let hip = joint(c, root, Limb::Hip, [side * 0.13, 0.75, 0.0]);
        let knee = joint(c, hip, Limb::Knee, [0.0, -0.34, 0.0]);
        let shoulder = joint(c, root, Limb::Shoulder, [side * 0.32, 1.26, 0.0]);
        let elbow = joint(c, shoulder, Limb::Elbow, [0.0, -0.27, 0.0]);
        build(c, art, mats, hip, &[(Pill, skin, [0.0, -0.17, 0.0], [0.19, 0.25, 0.19])]);
        build(c, art, mats, knee, &[
            (Pill, skin, [0.0, -0.17, 0.0], [0.17, 0.24, 0.17]),
            (Ball, skin, [0.0, -0.36, 0.05], [0.19, 0.14, 0.28]),
        ]);
        build(c, art, mats, shoulder, &[
            (Pill, skin, [0.0, -0.14, 0.0], [0.14, 0.2, 0.14]),
            (Pill, shirt, [0.0, -0.06, 0.0], [0.19, 0.13, 0.19]),
        ]);
        build(c, art, mats, elbow, &[(Pill, skin, [0.0, -0.13, 0.0], [0.13, 0.19, 0.13])]);
    }
}

/// Purple shirt, orange apron; the cashier wears a visor and hair bun, the helper is bald with a beard.
fn employee(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, role: usize) {
    let skin = if role == 0 { 0xc98a5c } else { 0x8a5538 };
    figure(c, art, mats, root, 0x9b7be0, false, skin);
    build(c, art, mats, root, &[
        (Cube, 0xffa21f, [0.0, 0.93, 0.215], [0.38, 0.46, 0.04]),
        (Cube, 0xffa21f, [-0.13, 1.23, 0.2], [0.07, 0.22, 0.04]),
        (Cube, 0xffa21f, [0.13, 1.23, 0.2], [0.07, 0.22, 0.04]),
        (Ball, 0xffffff, [-0.1, 1.7, 0.27], [0.09, 0.07, 0.05]),
        (Ball, 0xffffff, [0.1, 1.7, 0.27], [0.09, 0.07, 0.05]),
        (Ball, 0x1c1c1c, [-0.1, 1.7, 0.295], [0.05, 0.05, 0.03]),
        (Ball, 0x1c1c1c, [0.1, 1.7, 0.295], [0.05, 0.05, 0.03]),
        (Ball, 0xffffff, [0.0, 1.55, 0.265], [0.15, 0.05, 0.03]),
    ]);
    let extra: &[Part] = if role == 0 {
        &[(Ball, 0x2a1a16, [0.0, 1.85, -0.07], [0.62, 0.4, 0.58]), (Ball, 0x2a1a16, [0.0, 2.1, -0.14], [0.28, 0.26, 0.28]),
          (Disc, 0xffa21f, [0.0, 1.87, 0.12], [0.6, 0.05, 0.5])]
    } else {
        &[(Ball, 0x2a1a16, [0.0, 1.49, 0.16], [0.34, 0.13, 0.2])]
    };
    build(c, art, mats, root, extra);
}

fn scenery(mut c: Commands, mut art: ResMut<Art>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    art.shapes = vec![
        meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(14)),
        meshes.add(Capsule3d::new(0.5, 1.0).mesh().latitudes(8).longitudes(14)),
        meshes.add(ConicalFrustum { radius_top: 0.5, radius_bottom: 0.4, height: 1.0 }.mesh().resolution(16)),
        meshes.add(bun_mesh()),
    ];
    c.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: 10.0, min_height: 9.0 },
            ..OrthographicProjection::default_3d()
        }),
        Tonemapping::None,
        Msaa::Off,
        Transform::from_translation(CAM_OFFSET).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    c.spawn((DirectionalLight { illuminance: 6000.0, shadows_enabled: false, ..default() },
        Transform::from_xyz(4.0, 10.0, 6.0).looking_at(Vec3::ZERO, Vec3::Y)));
    c.insert_resource(AmbientLight { brightness: 260.0, ..default() });

    let root = c.spawn((Transform::default(), Visibility::default())).id();
    let mut p: Vec<Part> = vec![
        (Cube, 0xf3c3a8, [0.0, -0.1, 1.5], [17.0, 0.2, 14.0]),
        (Cube, 0x35295c, [0.0, -0.15, 10.0], [40.0, 0.2, 3.0]),
        // Stove, gas burner and tawa.
        (Cube, 0x8d9299, [STOVE.x, 0.45, STOVE.y], [2.4, 0.9, 1.2]),
        (Disc, 0x2b2b2e, [-0.5, 0.96, STOVE.y], [0.95, 0.1, 0.95]),
        (Disc, 0xd9921e, [-0.5, 1.02, STOVE.y], [0.5, 0.04, 0.5]),
        // Pantry shelf with sacks.
        (Cube, 0x8a5a32, [PANTRY.x, 0.4, PANTRY.y], [1.6, 0.8, 1.2]),
        (Ball, 0xe6d3a3, [-5.4, 1.0, -2.5], [0.6, 0.6, 0.6]),
        (Ball, 0x9b6a3c, [-4.7, 0.95, -2.3], [0.5, 0.4, 0.5]),
        (Ball, 0xc8402f, [-4.7, 0.95, -2.8], [0.45, 0.4, 0.45]),
        // Serving counter and cash box.
        (Cube, 0xb8432f, [0.0, 0.4, COUNTER.y], [4.4, 0.8, 0.8]),
        (Cube, 0xf2b134, [0.0, 0.85, COUNTER.y], [4.6, 0.1, 0.95]),
        (Cube, 0x2f6b5e, [CASH.x, 0.35, CASH.y], [0.8, 0.7, 0.8]),
    ];
    // Back and side walls under a wooden beam.
    p.extend([
        (Cube, 0xb9a9dd, [0.0, 1.5, -5.3], [16.6, 3.0, 0.2]),
        (Cube, 0xa894d0, [-8.3, 1.5, -1.4], [0.2, 3.0, 7.8]),
        (Cube, 0x8a3f1e, [0.0, 3.1, -5.2], [16.8, 0.3, 0.5]),
        (Cube, 0x8a3f1e, [-8.25, 3.1, -1.4], [0.45, 0.3, 7.9]),
        (Cube, 0x8a3f1e, [0.0, 0.15, -5.15], [16.4, 0.3, 0.1]),
        // Glass display case with snacks on two shelves.
        (Cube, 0xd9782e, [DISPLAY.x, 0.3, DISPLAY.y], [1.4, 0.6, 0.8]),
        (Cube, 0x5a2e6e, [DISPLAY.x, 1.0, DISPLAY.y - 0.35], [1.4, 0.8, 0.08]),
        (Cube, 0xd9782e, [DISPLAY.x, 1.43, DISPLAY.y - 0.15], [1.45, 0.08, 0.55]),
        (Cube, 0xf5e9d0, [DISPLAY.x, 1.0, DISPLAY.y - 0.05], [1.35, 0.04, 0.55]),
        (Cube, 0xd9782e, [DISPLAY.x - 0.69, 1.0, DISPLAY.y + 0.1], [0.05, 0.8, 0.05]),
        (Cube, 0xd9782e, [DISPLAY.x + 0.69, 1.0, DISPLAY.y + 0.1], [0.05, 0.8, 0.05]),
        // Hot chai machine.
        (Cube, 0xd9782e, [2.5, 0.45, -4.4], [0.9, 0.9, 0.8]),
        (Cube, 0x3a1e4a, [2.5, 1.35, -4.5], [0.7, 0.9, 0.5]),
        (Cube, 0xffd21f, [2.5, 1.6, -4.23], [0.45, 0.2, 0.04]),
        (Disc, 0xd23a2a, [2.5, 1.05, -4.2], [0.24, 0.3, 0.24]),
    ]);
    for i in 0..5 {
        let x = DISPLAY.x - 0.5 + 0.25 * i as f32;
        p.push((Ball, [0xe9a52c, 0xd9481c, 0x55a02a][i % 3], [x, 0.72, DISPLAY.y], [0.22, 0.2, 0.22]));
        p.push((Disc, [0xff4f8b, 0x3ee6d0, 0xffd21f][i % 3], [x, 1.14, DISPLAY.y], [0.17, 0.24, 0.17]));
    }
    // Menu boards showing a big vada pav.
    for x in [-6.3, -2.6, 5.2] {
        p.extend([
            (Cube, 0x3a1e4a, [x, 2.0, -5.17], [2.3, 1.5, 0.06]),
            (Cube, 0xffe9b8, [x, 2.0, -5.13], [2.1, 1.3, 0.04]),
            (Ball, 0xe8a048, [x, 2.3, -5.08], [1.2, 0.5, 0.1]),
            (Ball, 0xd9481c, [x, 2.02, -5.08], [1.3, 0.16, 0.12]),
            (Ball, 0xe9a52c, [x, 1.88, -5.07], [1.0, 0.4, 0.14]),
            (Ball, 0xfff0cf, [x, 1.62, -5.08], [1.2, 0.3, 0.1]),
        ]);
    }
    // Hanging dome lamps along the walls.
    for x in [-4.5, 0.9, 3.7, 7.0] {
        p.extend([
            (Cube, 0x3a2a2a, [x, 3.0, -4.6], [0.04, 0.8, 0.04]),
            (Ball, 0xe8551e, [x, 2.55, -4.6], [0.85, 0.55, 0.85]),
            (Disc, 0xfff3a0, [x, 2.36, -4.6], [0.7, 0.08, 0.7]),
        ]);
    }
    // Purple booth seats and wooden chairs beside each table.
    for t in TABLES {
        let side = t.x.signum();
        p.extend([
            (Cube, 0x7a3fd0, [t.x + side * 1.05, 0.3, t.y], [0.6, 0.6, 1.4]),
            (Cube, 0x8f55e8, [t.x + side * 1.35, 0.85, t.y], [0.25, 1.0, 1.4]),
            (Cube, 0xa4502c, [t.x - side * 0.95, 0.4, t.y], [0.45, 0.08, 0.5]),
            (Cube, 0xa4502c, [t.x - side * 1.15, 0.75, t.y], [0.08, 0.7, 0.5]),
            (Cube, 0x7a3a1e, [t.x - side * 0.95, 0.2, t.y], [0.3, 0.4, 0.35]),
        ]);
    }
    for t in TABLES {
        p.push((Disc, 0x8a5a32, [t.x, 0.35, t.y], [0.2, 0.7, 0.2]));
        p.push((Disc, 0xc56a2c, [t.x, 0.72, t.y], [1.3, 0.1, 1.3]));
    }
    for (x, z) in [(-7.6, -4.4), (7.6, -4.4), (-7.6, 1.0), (7.6, -1.8)] {
        p.push((Disc, 0xa4502c, [x, 0.3, z], [0.6, 0.6, 0.6]));
        p.push((Ball, 0x3f8f3a, [x, 0.95, z], [0.9, 1.0, 0.9]));
    }
    // Market buildings across the road.
    for (i, col) in [0xe58aa0, 0x5fa8d3, 0xf2c14e, 0x8bc48a, 0xc58bd9].into_iter().enumerate() {
        let x = -12.0 + 6.0 * i as f32;
        p.push((Cube, col, [x, 0.6, 13.0], [4.5, 1.2, 2.0]));
        p.push((Cube, 0x8a3b2a, [x, 1.3, 13.0], [4.8, 0.2, 2.3]));
    }
    build(&mut c, &mut art, &mut mats, root, &p);

    // A showpiece plate at the end of the serving counter.
    let plate = c.spawn((Transform::from_xyz(-1.55, 0.9, COUNTER.y).with_scale(Vec3::splat(0.95)), Visibility::default())).id();
    build(&mut c, &mut art, &mut mats, plate, &PLATE_PARTS);
    let hero = c.spawn((Transform::from_xyz(0.0, 0.04, -0.03).with_scale(Vec3::splat(1.1)), Visibility::default())).id();
    c.entity(plate).add_child(hero);
    build(&mut c, &mut art, &mut mats, hero, &VADA_PAV_PARTS);

    for (kind, at) in [(Display::Raw, Vec3::new(0.3, 0.9, STOVE.y - 0.2)), (Display::Ready, Vec3::new(0.3, 0.9, STOVE.y + 0.3)), (Display::Cash, Vec3::new(CASH.x, 0.7, CASH.y))] {
        c.spawn((Transform::from_translation(at), Visibility::default(), kind, Stack { shown: None }));
    }
    c.spawn((art.part(&mut mats, Cube, 0x39d353, Vec3::new(0.0, 2.0, STOVE.y), Vec3::ZERO), ProgressBar));
    for i in 0..5 {
        c.spawn((art.part(&mut mats, Ball, 0xe8e8e8, Vec3::ZERO, Vec3::ZERO), Smoke(i as f32 / 5.0)));
    }
}

fn dress_actors(
    mut c: Commands,
    mut art: ResMut<Art>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    players: Query<Entity, Added<Player>>,
    customers: Query<(Entity, &Customer), Added<Customer>>,
    staff: Query<(Entity, &Staff), Added<Staff>>,
) {
    for (e, member) in &staff {
        c.entity(e).insert((Transform::default(), Visibility::default()));
        employee(&mut c, &mut art, &mut mats, e, member.role);
        if member.role == 1 {
            let tray = c.spawn((Transform::from_xyz(0.0, 0.95, 0.55), Visibility::Hidden, Tray)).id();
            c.entity(e).add_child(tray);
            build(&mut c, &mut art, &mut mats, tray, &VADA_PAV_PARTS);
        }
    }
    for e in &players {
        c.entity(e).insert((Transform::default(), Visibility::default()));
        humanoid(&mut c, &mut art, &mut mats, e, 0xff4f8b, true);
        let stack = c.spawn((Transform::from_xyz(0.0, 0.95, 0.55), Visibility::default(), Stack { shown: None })).id();
        c.entity(e).add_child(stack);
    }
    for (e, customer) in &customers {
        let shirt = [0x2e86c1, 0x8e44ad, 0x27ae60, 0xc0392b, 0xd4ac0d][customer.ticket as usize % 5];
        c.entity(e).insert((Transform::default(), Visibility::default()));
        humanoid(&mut c, &mut art, &mut mats, e, shirt, false);
    }
}

fn animate(
    time: Res<Time>,
    mut actors: Query<(&Pos, &Facing, &mut Transform, &mut Gait, Option<&Player>, Option<&Staff>)>,
    mut joints: Query<(&Joint, &mut Transform), Without<Gait>>,
) {
    let dt = time.delta_secs().min(0.05);
    let ease = 1.0 - (-12.0 * dt).exp();
    for (pos, facing, mut t, mut gait, player, staff) in &mut actors {
        let step = Vec2::new(t.translation.x, t.translation.z).distance(pos.0);
        // The stride follows distance covered, so feet match the speed. Spawn jumps are ignored.
        if step < 1.0 { gait.phase += step * 4.2; }
        let walking = if step > 0.001 { 1.0 } else { 0.0 };
        gait.walk += (walking - gait.walk) * ease;
        let carrying = if player.is_some_and(|p| p.count > 0) || staff.is_some_and(|s| s.holding) { 1.0 } else { 0.0 };
        gait.carry += (carrying - gait.carry) * ease;
        // Two small rises per stride, plus slow breathing when standing.
        let lift = gait.phase.sin().abs() * 0.07 * gait.walk;
        let breathe = (time.elapsed_secs() * 2.5 + pos.0.y).sin() * 0.012 * (1.0 - gait.walk);
        t.translation = Vec3::new(pos.0.x, lift, pos.0.y);
        t.scale = Vec3::new(1.0, 1.0 + breathe, 1.0);
        if facing.0 != Vec2::ZERO {
            let goal = Quat::from_rotation_y(facing.0.x.atan2(facing.0.y)) * Quat::from_rotation_x(0.1 * gait.walk);
            t.rotation = t.rotation.slerp(goal, ease);
        }
    }
    for (joint, mut t) in &mut joints {
        let Ok((_, _, _, gait, _, _)) = actors.get(joint.owner) else { continue };
        // Left and right limbs run half a cycle apart.
        let p = gait.phase + if joint.side > 0.0 { std::f32::consts::PI } else { 0.0 };
        let (w, k) = (gait.walk, gait.carry);
        let (x, z) = match joint.kind {
            Limb::Hip => (p.sin() * 0.7 * w, 0.0),
            // The knee folds only while the leg swings forward.
            Limb::Knee => ((-p.cos()).max(0.0) * 1.3 * w + 0.04, 0.0),
            Limb::Shoulder => ((-p.sin() * 0.7 * w) * (1.0 - k) - 0.45 * k, joint.side * 0.16 * (1.0 - k)),
            Limb::Elbow => ((-0.2 - w * (0.35 + p.sin().max(0.0) * 0.5)) * (1.0 - k) - 1.15 * k, 0.0),
        };
        t.rotation = Quat::from_rotation_z(z) * Quat::from_rotation_x(x);
    }
}

fn helper_tray(staff: Query<(&Staff, &Children)>, mut trays: Query<&mut Visibility, With<Tray>>) {
    for (s, children) in &staff {
        for child in children {
            if let Ok(mut v) = trays.get_mut(*child) {
                *v = if s.holding { Visibility::Inherited } else { Visibility::Hidden };
            }
        }
    }
}

fn pop_and_wobble(mut c: Commands, time: Res<Time>, mut items: Query<(Entity, &mut Pop, &mut Transform)>) {
    for (e, mut p, mut t) in &mut items {
        p.0 += time.delta_secs() * 3.5;
        let x = p.0.min(1.0);
        t.scale = Vec3::splat(x + (x * std::f32::consts::PI).sin() * 0.6);
        if p.0 >= 1.0 { c.entity(e).remove::<Pop>(); }
    }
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
            // Items here stand for bundles of notes.
            Some(Display::Cash) => (Item::Food, data.cash_pile.div_ceil(20).min(12) as u32),
        };
        if stack.shown == Some(want) { continue; }
        let before = stack.shown.map_or(0, |s| s.1);
        stack.shown = Some(want);
        c.entity(e).despawn_related::<Children>();
        for i in 0..want.1 {
            let i = i as f32;
            let at = match display {
                None => Vec3::new(0.0, i * 0.44, 0.0),
                Some(Display::Cash) => Vec3::new(0.0, i * 0.09, 0.0),
                _ => Vec3::new((i % 4.0) * 0.3 - 0.1, (i / 4.0).floor() * 0.44, (i % 2.0) * 0.12),
            };
            let item = c.spawn((Transform::from_translation(at), Visibility::default())).id();
            c.entity(e).add_child(item);
            if i >= before as f32 { c.entity(item).insert(Pop(0.0)); }
            let parts: &[Part] = match (display, want.0) {
                (Some(Display::Cash), _) => &[(Cube, 0x3fae5a, [0.0, 0.0, 0.0], [0.55, 0.07, 0.32])],
                (_, Item::Food) => &VADA_PAV_PARTS,
                (_, Item::Raw) => &RAW_PARTS,
            };
            build(&mut c, &mut art, &mut mats, item, parts);
        }
    }
}

fn effects(
    time: Res<Time>,
    cooking: Res<Cooking>,
    data: Res<SaveData>,
    mut bar: Query<&mut Transform, (With<ProgressBar>, Without<Smoke>)>,
    mut smoke: Query<(&Smoke, &mut Transform)>,
) {
    let active = data.raw > 0 && data.ready < TRAY_LIMIT;
    for mut t in &mut bar {
        t.scale = if active { Vec3::new(2.0 * cooking.0.max(0.02), 0.18, 0.18) } else { Vec3::ZERO };
    }
    for (s, mut t) in &mut smoke {
        let age = (time.elapsed_secs() * 0.6 + s.0).fract();
        t.translation = Vec3::new(-0.5 + (age * 9.0 + s.0 * 6.0).sin() * 0.15, 1.1 + age * 1.6, STOVE.y);
        t.scale = Vec3::splat(if active { 0.3 * (1.0 - age) } else { 0.0 });
    }
}

fn follow(time: Res<Time>, player: Query<&Pos, With<Player>>, mut cam: Query<&mut Transform, With<Camera3d>>) {
    let (Ok(p), Ok(mut t)) = (player.single(), cam.single_mut()) else { return };
    let target = Vec3::new(p.0.x * 0.6, 0.0, p.0.y * 0.5 + 0.5) + CAM_OFFSET;
    t.translation = t.translation.lerp(target, 1.0 - (-5.0 * time.delta_secs()).exp());
}

pub struct ViewPlugin;
impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ClearColor(Color::srgb_u8(72, 48, 130)))
            .init_resource::<Art>()
            .add_systems(Startup, scenery)
            .add_systems(Update, (dress_actors, animate, helper_tray, update_stacks, pop_and_wobble, effects, follow).chain());
    }
}
