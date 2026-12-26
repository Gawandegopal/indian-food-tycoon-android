//! "Game feel": step signs, guide arrow, order bubbles, flying food, coins and combo pop-ups.
use crate::{economy::SaveData, game::{self, *}, ui::{text, UiFont}};
use game::State;
use bevy::prelude::*;

const PINK: Color = Color::srgb(1.0, 0.25, 0.55);
const PURPLE: Color = Color::srgba(0.12, 0.06, 0.25, 0.92);
const GREEN: Color = Color::srgb(0.1, 0.65, 0.35);
const ORANGE: Color = Color::srgb(0.95, 0.5, 0.05);
const RED: Color = Color::srgb(0.9, 0.1, 0.15);

/// A screen label that follows a point in the world.
#[derive(Component)]
struct Anchor(Vec3);
#[derive(Component)]
struct Sign(usize);
#[derive(Component)]
struct Bubble(Entity);
#[derive(Component)]
struct Word(f32);
#[derive(Component)]
struct Arrow;
#[derive(Component)]
struct Fly { from: Vec3, to: Vec3, t: f32 }
#[derive(Component)]
struct Spark { vel: Vec3, life: f32 }

#[derive(Resource)]
struct Kit { cube: Handle<Mesh>, ball: Handle<Mesh>, colors: Vec<Handle<StandardMaterial>> }
#[derive(Resource, Default)]
struct Seen { raw_held: u32, food_held: u32, served: u64, levels: u32, combo: u32, combo_time: f32, ready: bool }

const STEPS: [(&str, Vec2, f32); 4] = [("1 GRAB", PANTRY, 1.9), ("2 COOK", STOVE, 2.3), ("3 SERVE", SERVE_SPOT, 1.9), ("4 CASH ₹", CASH, 1.7)];

fn label(c: &mut Commands, font: &UiFont, s: &str, size: f32, bg: Color, at: Vec3) -> Entity {
    c.spawn((Anchor(at), GlobalZIndex(-1), BackgroundColor(bg), BorderRadius::all(Val::Px(14.0)),
        Node { position_type: PositionType::Absolute, padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)), ..default() }))
        .with_child(text(font, s, size))
        .id()
}

fn setup(mut c: Commands, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let colors = [0xffd21f, 0xff4f8b, 0x3ee6d0, 0xf0c27b, 0xf3e2b8].map(|h: u32| mats.add(StandardMaterial {
        base_color: Color::srgb_u8((h >> 16) as u8, (h >> 8) as u8, h as u8),
        unlit: true,
        ..default()
    })).to_vec();
    let kit = Kit { cube: meshes.add(Cuboid::from_length(1.0)), ball: meshes.add(Sphere::new(0.5).mesh().ico(1).unwrap()), colors };
    c.spawn((Arrow, Mesh3d(meshes.add(Cone::new(0.3, 0.6))), MeshMaterial3d(kit.colors[0].clone()),
        Transform::from_rotation(Quat::from_rotation_x(std::f32::consts::PI))));
    c.insert_resource(kit);
}

fn signs(mut c: Commands, font: Res<UiFont>, mut done: Local<bool>) {
    if *done { return; }
    *done = true;
    for (i, (name, at, height)) in STEPS.into_iter().enumerate() {
        let e = label(&mut c, &font, name, 17.0, PURPLE, Vec3::new(at.x, height, at.y));
        c.entity(e).insert(Sign(i));
    }
}

/// Points at the next thing to do and lights up its sign.
fn guide(
    time: Res<Time>,
    data: Res<SaveData>,
    player: Query<&Player>,
    mut arrow: Query<&mut Transform, With<Arrow>>,
    mut signs: Query<(&Sign, &mut BackgroundColor)>,
) {
    let Ok(p) = player.single() else { return };
    let step = if p.count > 0 && p.item == Item::Food { 2 }
        else if p.count > 0 { 1 }
        else if data.cash_pile > 0 { 3 }
        else if data.ready > 0 || data.raw > 0 { 1 }
        else { 0 };
    for (s, mut bg) in &mut signs { bg.0 = if s.0 == step { PINK } else { PURPLE }; }
    let (_, at, height) = STEPS[step];
    for mut t in &mut arrow {
        t.translation = Vec3::new(at.x, height + 1.2 + (time.elapsed_secs() * 6.0).sin() * 0.2, at.y);
    }
}

fn bubbles(
    mut c: Commands,
    font: Res<UiFont>,
    new: Query<Entity, Added<Customer>>,
    customers: Query<(&Customer, &Pos)>,
    mut list: Query<(Entity, &Bubble, &mut Anchor, &mut BackgroundColor, &Children, &mut Visibility)>,
    mut texts: Query<&mut Text>,
) {
    for owner in &new {
        let e = label(&mut c, &font, "", 16.0, GREEN, Vec3::ZERO);
        c.entity(e).insert(Bubble(owner));
    }
    // Only the customer being served shows an order, so the queue stays readable.
    let front = customers.iter().filter(|x| x.0.state == State::Queued).map(|x| x.0.ticket).min();
    for (e, bubble, mut anchor, mut bg, children, mut shown) in &mut list {
        let Ok((cust, pos)) = customers.get(bubble.0) else { c.entity(e).despawn(); continue };
        anchor.0 = Vec3::new(pos.0.x, 2.7, pos.0.y);
        let (s, color) = match cust.state {
            State::Queued if cust.patience > 30.0 => (format!("{}x vada pav", cust.wants), GREEN),
            State::Queued if cust.patience > 12.0 => (format!("{}x waiting...", cust.wants), ORANGE),
            State::Queued => (format!("{}x HURRY!", cust.wants), RED),
            State::Eating(_) => ("yum!".into(), PINK),
            State::Leaving if cust.happy => ("W food".into(), PINK),
            State::Leaving => ("L service".into(), RED),
        };
        bg.0 = color;
        *shown = if cust.state == State::Queued && Some(cust.ticket) != front { Visibility::Hidden } else { Visibility::Inherited };
        for child in children {
            if let Ok(mut t) = texts.get_mut(*child) { if t.0 != s { t.0 = s.clone(); } }
        }
    }
}

fn burst(c: &mut Commands, kit: &Kit, at: Vec3, count: u32, confetti: bool) {
    for i in 0..count {
        let a = i as f32 * 2.4;
        let r = 1.0 + (i % 4) as f32 * 0.5;
        let color = if confetti { i as usize % 3 } else { 0 };
        c.spawn((Mesh3d(if confetti { kit.cube.clone() } else { kit.ball.clone() }), MeshMaterial3d(kit.colors[color].clone()),
            Transform::from_translation(at).with_scale(Vec3::splat(0.2)),
            Spark { vel: Vec3::new(a.cos() * r, 4.0 + (i % 3) as f32, a.sin() * r), life: 1.0 }));
    }
}

/// Watches the game state for changes and reacts to them.
fn react(
    mut c: Commands,
    time: Res<Time>,
    font: Res<UiFont>,
    kit: Res<Kit>,
    data: Res<SaveData>,
    player: Query<(&Player, &Pos)>,
    mut earned: EventReader<Earned>,
    mut seen: ResMut<Seen>,
) {
    let Ok((p, pos)) = player.single() else { return };
    let me = Vec3::new(pos.0.x, 1.4, pos.0.y);
    let (raw, food) = if p.item == Item::Raw { (p.count, 0) } else { (0, p.count) };
    let levels: u32 = data.levels.iter().sum();
    if !seen.ready {
        *seen = Seen { raw_held: raw, food_held: food, served: data.served, levels, ready: true, ..default() };
    }
    let fly = |c: &mut Commands, color: usize, from: Vec3, to: Vec3| {
        c.spawn((Mesh3d(kit.ball.clone()), MeshMaterial3d(kit.colors[color].clone()),
            Transform::from_translation(from).with_scale(Vec3::new(0.45, 0.3, 0.45)), Fly { from, to, t: 0.0 }));
    };
    if raw > seen.raw_held { fly(&mut c, 4, Vec3::new(PANTRY.x, 1.0, PANTRY.y), me); }
    if raw < seen.raw_held { fly(&mut c, 4, me, Vec3::new(STOVE.x, 1.1, STOVE.y)); }
    if food > seen.food_held { fly(&mut c, 3, Vec3::new(STOVE.x, 1.1, STOVE.y), me); }
    seen.combo_time -= time.delta_secs();
    if data.served > seen.served {
        fly(&mut c, 3, me, Vec3::new(0.0, 1.2, 2.4));
        seen.combo = if seen.combo_time > 0.0 { seen.combo + 1 } else { 1 };
        seen.combo_time = 3.0;
        let s = if seen.combo > 1 { format!("COMBO x{}", seen.combo) } else { "SLAY!".into() };
        let e = label(&mut c, &font, &s, 28.0, PINK, Vec3::new(0.0, 3.2, 1.5));
        c.entity(e).insert(Word(1.0));
    }
    for money in earned.read() {
        let at = Vec3::new(CASH.x, 1.2, CASH.y);
        burst(&mut c, &kit, at, 18, false);
        let e = label(&mut c, &font, &format!("+₹{}", money.0), 32.0, GREEN, at + Vec3::Y);
        c.entity(e).insert(Word(1.2));
    }
    if levels > seen.levels {
        burst(&mut c, &kit, me, 36, true);
        let e = label(&mut c, &font, "LEVEL UP!", 34.0, ORANGE, me + Vec3::Y * 1.5);
        c.entity(e).insert(Word(1.4));
    }
    (seen.raw_held, seen.food_held, seen.served, seen.levels) = (raw, food, data.served, levels);
}

fn motion(
    mut c: Commands,
    time: Res<Time>,
    mut flying: Query<(Entity, &mut Fly, &mut Transform), Without<Spark>>,
    mut sparks: Query<(Entity, &mut Spark, &mut Transform), Without<Fly>>,
    mut words: Query<(Entity, &mut Word, &mut Anchor)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut f, mut t) in &mut flying {
        f.t += dt * 3.5;
        t.translation = f.from.lerp(f.to, f.t.min(1.0)) + Vec3::Y * (f.t.min(1.0) * std::f32::consts::PI).sin() * 1.5;
        t.rotate_y(dt * 14.0);
        if f.t >= 1.0 { c.entity(e).despawn(); }
    }
    for (e, mut s, mut t) in &mut sparks {
        s.vel.y -= 12.0 * dt;
        s.life -= dt;
        t.translation += s.vel * dt;
        t.rotate_x(dt * 9.0);
        t.scale = Vec3::splat(0.22 * s.life.max(0.0));
        if s.life <= 0.0 { c.entity(e).despawn(); }
    }
    for (e, mut w, mut a) in &mut words {
        w.0 -= dt;
        a.0.y += dt * 1.2;
        if w.0 <= 0.0 { c.entity(e).despawn(); }
    }
}

fn place(
    camera: Query<(&Camera, &GlobalTransform)>,
    scale: Res<UiScale>,
    mut labels: Query<(&Anchor, &mut Node, &ComputedNode)>,
) {
    let Ok((cam, tf)) = camera.single() else { return };
    for (anchor, mut node, size) in &mut labels {
        if let Ok(at) = cam.world_to_viewport(tf, anchor.0) {
            let half = size.size().x * size.inverse_scale_factor() * 0.5;
            node.left = Val::Px((at.x - half) / scale.0);
            node.top = Val::Px(at.y / scale.0 - 14.0);
        }
    }
}

pub struct JuicePlugin;
impl Plugin for JuicePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Seen>()
            .add_systems(Startup, setup)
            // The font exists only after UI startup, so signs are made on the first frame.
            .add_systems(Update, (signs, guide, bubbles, react, motion, place).chain());
    }
}
