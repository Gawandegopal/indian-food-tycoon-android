//! Gameplay rules only: no meshes or UI, so it runs headless in tests.
use crate::economy::SaveData;
use bevy::prelude::*;

pub const DISPLAY: Vec2 = Vec2::new(-3.3, 1.2);
pub const PANTRY: Vec2 = Vec2::new(-5.0, -2.5);
pub const STOVE: Vec2 = Vec2::new(0.0, -3.5);
pub const COUNTER: Vec2 = Vec2::new(0.0, 1.2);
pub const CASH: Vec2 = Vec2::new(4.0, 0.0);
pub const SERVE_SPOT: Vec2 = Vec2::new(0.0, 0.2);
pub const TABLES: [Vec2; 4] = [Vec2::new(-5.5, 3.5), Vec2::new(5.5, 3.5), Vec2::new(-5.5, 6.5), Vec2::new(5.5, 6.5)];
pub const REACH: f32 = 1.5;
pub const TRAY_LIMIT: u32 = 8;
const QUEUE_MAX: usize = 4;
const PLAYER_RADIUS: f32 = 0.4;

/// Solid boxes as (centre, half size).
pub const OBSTACLES: [(Vec2, Vec2); 5] = [
    (DISPLAY, Vec2::new(0.7, 0.4)),
    (PANTRY, Vec2::new(0.8, 0.6)),
    (STOVE, Vec2::new(1.2, 0.6)),
    (COUNTER, Vec2::new(2.2, 0.4)),
    (CASH, Vec2::new(0.4, 0.4)),
];

#[derive(Component)]
pub struct Pos(pub Vec2);
#[derive(Component, Default)]
pub struct Facing(pub Vec2);

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Item { #[default] Raw, Food }

#[derive(Component, Default)]
pub struct Player { pub item: Item, pub count: u32 }

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum State { Queued, Eating(f32), Leaving }

#[derive(Component)]
pub struct Customer { pub state: State, pub wants: u32, pub order: u32, pub patience: f32, pub ticket: u64, pub table: usize, pub happy: bool }

/// A hired employee: 0 is the cashier, 1 the helper.
#[derive(Component)]
pub struct Staff { pub role: usize, pub holding: bool, wait: f32 }

/// Movement request from controls: a direction, or a ground point to walk to.
#[derive(Resource, Default)]
pub struct MoveInput { pub dir: Vec2, pub target: Option<Vec2> }

#[derive(Resource, Default)]
pub struct Paused(pub bool);

#[derive(Resource, Default)]
pub struct Cooking(pub f32);

#[derive(Resource, Default)]
struct Timers { transfer: f32, spawn: f32, ticket: u64 }

#[derive(Event)]
pub struct Earned(pub u64);

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MoveInput>()
            .init_resource::<Paused>()
            .init_resource::<Cooking>()
            .init_resource::<Timers>()
            .add_event::<Earned>()
            .add_systems(Startup, spawn_player)
            .add_systems(Update, (move_player, interact, cook, staff_work, spawn_customers, run_customers)
                .chain()
                .run_if(|p: Res<Paused>| !p.0));
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((Player::default(), Pos(Vec2::new(-2.0, -1.0)), Facing(Vec2::Y)));
}

pub fn blocked(p: Vec2) -> bool {
    p.x.abs() > 8.0 || p.y < -5.0 || p.y > 8.0
        || OBSTACLES.iter().any(|(c, h)| {
            let d = (p - *c).abs();
            d.x < h.x + PLAYER_RADIUS && d.y < h.y + PLAYER_RADIUS
        })
}

fn move_player(time: Res<Time>, data: Res<SaveData>, mut input: ResMut<MoveInput>, mut q: Query<(&mut Pos, &mut Facing), With<Player>>) {
    let Ok((mut pos, mut facing)) = q.single_mut() else { return };
    let mut dir = input.dir.clamp_length_max(1.0);
    if dir != Vec2::ZERO {
        input.target = None;
    } else if let Some(t) = input.target {
        let d = t - pos.0;
        if d.length() < 0.15 { input.target = None; } else { dir = d.normalize(); }
    }
    if dir == Vec2::ZERO { return; }
    // Cap the step so a slow frame cannot tunnel through a counter.
    let step = dir * data.move_speed() * time.delta_secs().min(0.05);
    // Move one axis at a time so the player slides along walls.
    for delta in [Vec2::new(step.x, 0.0), Vec2::new(0.0, step.y)] {
        if !blocked(pos.0 + delta) { pos.0 += delta; }
    }
    facing.0 = dir;
}

/// Standing near a station transfers one item (or the cash pile) automatically.
fn interact(
    time: Res<Time>,
    mut timers: ResMut<Timers>,
    mut data: ResMut<SaveData>,
    mut players: Query<(&Pos, &mut Player)>,
    mut customers: Query<&mut Customer>,
    mut earned: EventWriter<Earned>,
) {
    let Ok((pos, mut p)) = players.single_mut() else { return };
    let near = |z: Vec2| pos.0.distance(z) < REACH;
    if near(CASH) && data.cash_pile > 0 {
        data.money += data.cash_pile;
        earned.write(Earned(data.cash_pile));
        data.cash_pile = 0;
    }
    timers.transfer -= time.delta_secs();
    if timers.transfer > 0.0 { return; }
    let cap = data.capacity();
    let mut done = false;
    if near(PANTRY) && (p.count == 0 || p.item == Item::Raw) && p.count < cap {
        p.item = Item::Raw;
        p.count += 1;
        done = true;
    } else if near(STOVE) {
        if p.item == Item::Raw && p.count > 0 {
            if data.raw < TRAY_LIMIT { p.count -= 1; data.raw += 1; done = true; }
        } else if data.ready > 0 && p.count < cap {
            p.item = Item::Food;
            p.count += 1;
            data.ready -= 1;
            done = true;
        }
    } else if near(SERVE_SPOT) && p.item == Item::Food && p.count > 0 {
        // Only the front of the queue can be served.
        if let Some(mut c) = customers.iter_mut().filter(|c| c.state == State::Queued).min_by_key(|c| c.ticket) {
            p.count -= 1;
            give(&mut c, &mut data);
            done = true;
        }
    }
    if done { timers.transfer = 0.25; }
}

fn give(c: &mut Customer, data: &mut SaveData) {
    c.wants -= 1;
    data.served += 1;
    c.patience = 40.0;
    if c.wants == 0 { c.state = State::Eating(4.0); }
}

/// The cashier banks payments; the helper carries cooked food from the stove to the queue.
fn staff_work(
    mut commands: Commands,
    time: Res<Time>,
    mut data: ResMut<SaveData>,
    mut staff: Query<(Entity, &mut Staff, &mut Pos, &mut Facing)>,
    mut customers: Query<&mut Customer>,
    mut earned: EventWriter<Earned>,
) {
    let dt = time.delta_secs().min(0.05);
    for role in 0..2 {
        if data.hired[role] && !staff.iter().any(|s| s.1.role == role) {
            let at = if role == 0 { Vec2::new(5.1, 0.0) } else { Vec2::new(1.7, -1.8) };
            commands.spawn((Staff { role, holding: false, wait: 0.0 }, Pos(at), Facing(Vec2::Y)));
        }
    }
    for (entity, mut s, mut pos, mut facing) in &mut staff {
        // A save reset sends staff home.
        if !data.hired[s.role] { commands.entity(entity).despawn(); continue; }
        s.wait -= dt;
        if s.role == 0 {
            if data.cash_pile > 0 && s.wait <= 0.0 {
                data.money += data.cash_pile;
                earned.write(Earned(data.cash_pile));
                data.cash_pile = 0;
                s.wait = 3.0;
            }
            continue;
        }
        let goal = if s.holding { Vec2::new(1.2, 0.2) } else { Vec2::new(1.7, -2.2) };
        let d = goal - pos.0;
        if d.length() > 0.1 {
            facing.0 = d.normalize();
            pos.0 += facing.0 * (2.5 * dt).min(d.length());
        } else if s.wait <= 0.0 {
            if s.holding {
                if let Some(mut c) = customers.iter_mut().filter(|c| c.state == State::Queued).min_by_key(|c| c.ticket) {
                    give(&mut c, &mut data);
                    s.holding = false;
                    s.wait = 1.0;
                }
            } else if data.ready > 0 {
                data.ready -= 1;
                s.holding = true;
                s.wait = 0.6;
            }
        }
    }
}

fn cook(time: Res<Time>, mut progress: ResMut<Cooking>, mut data: ResMut<SaveData>) {
    if data.raw == 0 || data.ready >= TRAY_LIMIT {
        progress.0 = 0.0;
        return;
    }
    progress.0 += time.delta_secs() / data.cook_seconds();
    if progress.0 >= 1.0 {
        progress.0 = 0.0;
        data.raw -= 1;
        data.ready += 1;
    }
}

fn spawn_customers(mut commands: Commands, time: Res<Time>, data: Res<SaveData>, mut t: ResMut<Timers>, q: Query<&Customer>) {
    t.spawn -= time.delta_secs();
    if t.spawn > 0.0 || q.iter().filter(|c| c.state == State::Queued).count() >= QUEUE_MAX { return; }
    // Demand rises as more food is served.
    t.spawn = (5.0 - data.served as f32 * 0.02).max(2.0);
    t.ticket += 1;
    let wants = 1 + if data.served >= 10 { (t.ticket % 2) as u32 } else { 0 };
    commands.spawn((
        Customer { state: State::Queued, wants, order: wants, patience: 60.0, ticket: t.ticket, table: t.ticket as usize % TABLES.len(), happy: false },
        Pos(Vec2::new(-10.0, 8.0)),
        Facing(Vec2::X),
    ));
}

fn run_customers(
    mut commands: Commands,
    time: Res<Time>,
    mut data: ResMut<SaveData>,
    mut q: Query<(Entity, &mut Customer, &mut Pos, &mut Facing)>,
) {
    let dt = time.delta_secs().min(0.1);
    let mut line: Vec<u64> = q.iter().filter(|x| x.1.state == State::Queued).map(|x| x.1.ticket).collect();
    line.sort_unstable();
    let price = data.price();
    for (entity, mut c, mut pos, mut facing) in &mut q {
        let goal = match c.state {
            State::Queued => Vec2::new(0.0, 2.4 + 1.2 * line.iter().position(|t| *t == c.ticket).unwrap_or(0) as f32),
            State::Eating(_) => TABLES[c.table] + Vec2::new(0.0, 0.9),
            State::Leaving => Vec2::new(11.0, 8.0),
        };
        let d = goal - pos.0;
        let arrived = d.length() < 0.1;
        if !arrived {
            facing.0 = d.normalize();
            pos.0 += facing.0 * (3.0 * dt).min(d.length());
        }
        match c.state {
            State::Queued => {
                if arrived { facing.0 = Vec2::NEG_Y; }
                c.patience -= dt;
                if c.patience <= 0.0 { c.state = State::Leaving; }
            }
            State::Eating(left) if arrived => {
                if left > dt {
                    c.state = State::Eating(left - dt);
                } else {
                    // Pay for the whole order after eating.
                    let order = c.order as u64;
                    data.cash_pile += price * order;
                    c.happy = true;
                    c.state = State::Leaving;
                }
            }
            State::Leaving if arrived => commands.entity(entity).despawn(),
            _ => {}
        }
    }
}
