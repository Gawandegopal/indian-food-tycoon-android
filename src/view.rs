//! Procedural low-poly art: every model is built from a few shared meshes and materials.
use crate::{economy::SaveData, game::*};
use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*, render::camera::ScalingMode};
use std::collections::HashMap;

const CAM_OFFSET: Vec3 = Vec3::new(9.0, 14.0, 14.0);

#[derive(Clone, Copy)]
pub enum Shape { Cube, Ball, Disc }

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

use Shape::{Ball, Cube, Disc};
type Part = (Shape, u32, [f32; 3], [f32; 3]);

fn build(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, parts: &[Part]) {
    for &(s, col, at, size) in parts {
        let child = c.spawn(art.part(mats, s, col, at.into(), size.into())).id();
        c.entity(root).add_child(child);
    }
}

const VADA_PAV_PARTS: [Part; 4] = [
    (Disc, 0xf0c27b, [0.0, 0.05, 0.0], [0.5, 0.1, 0.4]),
    (Disc, 0x4f9d3a, [0.0, 0.12, 0.0], [0.44, 0.04, 0.34]),
    (Ball, 0xd9921e, [0.0, 0.18, 0.0], [0.38, 0.16, 0.32]),
    (Ball, 0xf0c27b, [0.0, 0.27, 0.0], [0.5, 0.14, 0.4]),
];
const RAW_PARTS: [Part; 2] = [
    (Cube, 0xf3e2b8, [0.0, 0.08, 0.0], [0.45, 0.16, 0.35]),
    (Ball, 0x9b6a3c, [0.08, 0.2, 0.0], [0.22, 0.18, 0.2]),
];

#[derive(Component)]
struct Leg(f32);
#[derive(Component)]
struct Arm(f32);
/// Springy entrance for a newly added item.
#[derive(Component)]
struct Pop(f32);
#[derive(Component)]
struct Stack { shown: Option<(Item, u32)> }
#[derive(Component, Clone, Copy)]
enum Display { Raw, Ready, Cash }
#[derive(Component)]
struct ProgressBar;
#[derive(Component)]
struct Smoke(f32);

fn humanoid(c: &mut Commands, art: &mut Art, mats: &mut Assets<StandardMaterial>, root: Entity, shirt: u32, chef: bool) {
    build(c, art, mats, root, &[
        (Disc, shirt, [0.0, 0.85, 0.0], [0.6, 0.7, 0.45]),
        (Ball, 0xc68a5e, [0.0, 1.45, 0.0], [0.48, 0.5, 0.48]),
        (Ball, 0x241a16, [0.0, 1.6, -0.04], [0.5, 0.3, 0.5]),
        (Ball, 0x1c1c1c, [-0.1, 1.47, 0.22], [0.06, 0.07, 0.05]),
        (Ball, 0x1c1c1c, [0.1, 1.47, 0.22], [0.06, 0.07, 0.05]),
    ]);
    if chef {
        build(c, art, mats, root, &[(Disc, 0xffffff, [0.0, 1.82, 0.0], [0.4, 0.3, 0.4])]);
    }
    for x in [-0.38f32, 0.38] {
        let arm = c.spawn((art.part(mats, Cube, shirt, Vec3::new(x, 0.92, 0.0), Vec3::new(0.14, 0.5, 0.16)), Arm(x.signum()))).id();
        c.entity(root).add_child(arm);
    }
    for x in [-0.15, 0.15] {
        let leg = c.spawn((art.part(mats, Cube, 0x33406b, Vec3::new(x, 0.28, 0.0), Vec3::new(0.18, 0.55, 0.2)), Leg(x.signum()))).id();
        c.entity(root).add_child(leg);
    }
}

fn scenery(mut c: Commands, mut art: ResMut<Art>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    art.shapes = vec![
        meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        meshes.add(Sphere::new(0.5).mesh().ico(2).unwrap()),
        meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(14)),
    ];
    c.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: 12.0, min_height: 11.0 },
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
        (Cube, 0xf5a97f, [0.0, -0.1, 1.5], [17.0, 0.2, 14.0]),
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
    // Striped awning posts and the back wall of the stall.
    for i in 0..14 {
        let x = -6.5 + i as f32;
        let col = if i % 2 == 0 { 0xff4f8b } else { 0x3ee6d0 };
        p.push((Cube, col, [x, 1.3, -5.2], [1.0, 2.6, 0.2]));
        p.push((Cube, col, [x, 2.75, -4.85], [1.0, 0.15, 0.9]));
        // Marigold garland.
        p.push((Ball, if i % 2 == 0 { 0xffb000 } else { 0xf4641e }, [x, 2.45, -4.4], [0.35, 0.35, 0.35]));
    }
    for t in TABLES {
        p.push((Disc, 0x8a5a32, [t.x, 0.35, t.y], [0.2, 0.7, 0.2]));
        p.push((Disc, 0x8f5cff, [t.x, 0.72, t.y], [1.3, 0.1, 1.3]));
    }
    for (x, z) in [(-7.6, -4.4), (7.6, -4.4), (-7.6, 1.0), (7.6, 1.0)] {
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
) {
    for e in &players {
        c.entity(e).insert((Transform::default(), Visibility::default()));
        humanoid(&mut c, &mut art, &mut mats, e, 0xff4f8b, true);
        let stack = c.spawn((Transform::from_xyz(0.0, 0.8, 0.55), Visibility::default(), Stack { shown: None })).id();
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
    mut actors: Query<(&Pos, &Facing, &mut Transform, &Children, Option<&Player>)>,
    mut legs: Query<(&Leg, &mut Transform), (Without<Pos>, Without<Arm>)>,
    mut arms: Query<(&Arm, &mut Transform), (Without<Pos>, Without<Leg>)>,
) {
    for (pos, facing, mut t, children, player) in &mut actors {
        let moved = Vec2::new(t.translation.x, t.translation.z).distance_squared(pos.0) > 1e-6;
        // Offset each actor so a queue does not bounce in unison.
        let phase = time.elapsed_secs() * if moved { 13.0 } else { 3.0 } + pos.0.y * 2.0;
        let bounce = phase.sin().abs();
        t.translation = Vec3::new(pos.0.x, if moved { bounce * 0.22 } else { 0.0 }, pos.0.y);
        let squash = if moved { (bounce - 0.5) * 0.16 } else { phase.sin() * 0.025 };
        t.scale = Vec3::new(1.0 - squash * 0.6, 1.0 + squash, 1.0 - squash * 0.6);
        if facing.0 != Vec2::ZERO {
            let lean = Quat::from_rotation_x(if moved { 0.16 } else { 0.0 });
            let roll = Quat::from_rotation_z(if moved { phase.sin() * 0.09 } else { 0.0 });
            let goal = Quat::from_rotation_y(facing.0.x.atan2(facing.0.y)) * lean * roll;
            t.rotation = t.rotation.slerp(goal, 1.0 - (-14.0 * time.delta_secs()).exp());
        }
        let carrying = player.is_some_and(|p| p.count > 0);
        for child in children {
            if let Ok((leg, mut lt)) = legs.get_mut(*child) {
                let swing = if moved { phase.sin() * 0.9 * leg.0 } else { 0.0 };
                lt.rotation = Quat::from_rotation_x(swing);
                lt.translation.z = swing * 0.22;
            }
            if let Ok((arm, mut at)) = arms.get_mut(*child) {
                let swing = if carrying { -1.4 } else if moved { -phase.sin() * arm.0 } else { phase.sin() * 0.08 * arm.0 };
                at.rotation = Quat::from_rotation_x(swing);
                at.translation = Vec3::new(0.38 * arm.0, 1.15, 0.0) + at.rotation * Vec3::new(0.0, -0.23, 0.0);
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
                None => Vec3::new(0.0, i * 0.34, 0.0),
                Some(Display::Cash) => Vec3::new(0.0, i * 0.09, 0.0),
                _ => Vec3::new((i % 4.0) * 0.27, (i / 4.0).floor() * 0.3, 0.0),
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
            .add_systems(Update, (dress_actors, animate, update_stacks, pop_and_wobble, effects, follow).chain());
    }
}
