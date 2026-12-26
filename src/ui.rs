//! HUD, pause menu and all input (keyboard, mouse, touch).
use crate::{economy::{SaveData, Upgrade, VADA_PAV}, game::*};
use bevy::{prelude::*, window::{MonitorSelection, PrimaryWindow, WindowMode}};

#[derive(Component)]
enum Label { Money, Info, Upgrade(Upgrade) }
#[derive(Component, Clone, Copy)]
enum Action { Buy(Upgrade), Pause, Reset }
#[derive(Component)]
struct PauseMenu;
#[derive(Component)]
struct Float(f32);
#[derive(Component)]
struct StickBase;
#[derive(Component)]
struct StickKnob;
#[derive(Resource)]
struct UiFont(Handle<Font>);
/// The finger currently driving the joystick and where it started.
#[derive(Resource, Default)]
struct Stick(Option<(u64, Vec2)>);
#[derive(Resource, Default)]
struct ResetArmed(bool);

const PANEL: Color = Color::srgba(0.18, 0.08, 0.05, 0.85);

fn text(font: &UiFont, s: impl Into<String>, size: f32) -> impl Bundle {
    (Text::new(s), TextFont { font: font.0.clone(), font_size: size, ..default() }, TextColor(Color::WHITE))
}

fn button(c: &mut ChildSpawnerCommands, font: &UiFont, action: Action, s: &str, label: Option<Label>) {
    c.spawn((Button, action, BackgroundColor(PANEL), BorderRadius::all(Val::Px(12.0)),
        Node { min_width: Val::Px(120.0), min_height: Val::Px(52.0), padding: UiRect::all(Val::Px(8.0)),
            justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }))
        .with_children(|b| {
            let mut t = b.spawn((text(font, s, 18.0), TextLayout::new_with_justify(JustifyText::Center)));
            if let Some(l) = label { t.insert(l); }
        });
}

fn setup(mut c: Commands, mut fonts: ResMut<Assets<Font>>) {
    // Embedded so the EXE needs no asset folder; Noto Sans includes the rupee sign.
    let font = Font::try_from_bytes(include_bytes!("../assets/fonts/NotoSans-Regular.ttf").to_vec()).expect("valid bundled font");
    let font = UiFont(fonts.add(font));
    // Margins double as a simple safe area for notches and navigation bars.
    c.spawn(Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(Val::Px(20.0), Val::Px(28.0)), ..default() })
        .with_children(|root| {
            root.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexStart, ..default() })
                .with_children(|top| {
                    top.spawn((BackgroundColor(PANEL), BorderRadius::all(Val::Px(12.0)),
                        Node { flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(10.0)), max_width: Val::Percent(75.0), ..default() }))
                        .with_children(|b| {
                            b.spawn((text(&font, "", 30.0), Label::Money));
                            b.spawn((text(&font, "", 16.0), Label::Info));
                        });
                    button(top, &font, Action::Pause, "Pause", None);
                });
            root.spawn(Node { flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::Center, column_gap: Val::Px(8.0), row_gap: Val::Px(8.0), ..default() })
                .with_children(|bar| {
                    for u in Upgrade::ALL { button(bar, &font, Action::Buy(u), "", Some(Label::Upgrade(u))); }
                });
        });
    c.spawn((PauseMenu, GlobalZIndex(5), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)), Visibility::Hidden,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, row_gap: Val::Px(14.0), ..default() }))
        .with_children(|m| {
            m.spawn(text(&font, "Indian Food Tycoon", 34.0));
            button(m, &font, Action::Pause, "Resume", None);
            button(m, &font, Action::Reset, "Reset save (press twice)", None);
            m.spawn(text(&font, "WASD / arrows / click / drag to move\nF11 fullscreen   F5 save   Esc pause", 16.0));
        });
    for (size, color) in [(120.0, 0.25), (56.0, 0.6)] {
        let mut e = c.spawn((BackgroundColor(Color::srgba(1.0, 1.0, 1.0, color)), BorderRadius::MAX, Visibility::Hidden, GlobalZIndex(3),
            Node { position_type: PositionType::Absolute, width: Val::Px(size), height: Val::Px(size), ..default() }));
        if size > 100.0 { e.insert(StickBase); } else { e.insert(StickKnob); }
    }
    c.insert_resource(font);
}

/// Scales the whole UI with the shorter window side, so phones and 4K both read well.
fn scale_ui(window: Query<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>) {
    let Ok(w) = window.single() else { return };
    let s = (w.width().min(w.height()) / 640.0).clamp(0.65, 3.0);
    if (scale.0 - s).abs() > 0.01 { scale.0 = s; }
}

fn refresh(data: Res<SaveData>, player: Query<&Player>, mut labels: Query<(&Label, &mut Text)>) {
    let Ok(p) = player.single() else { return };
    let hint = if data.cash_pile > 0 { "Collect the cash at the green box" }
        else if p.count > 0 && p.item == Item::Food { "Serve: stand behind the counter" }
        else if p.count > 0 { "Take the ingredients to the stove" }
        else if data.ready > 0 { "Pick up vada pav at the stove" }
        else if data.raw > 0 { "Cooking..." }
        else { "Fetch ingredients from the brown shelf" };
    for (label, mut t) in &mut labels {
        let s = match *label {
            Label::Money => format!("₹{}", data.money),
            Label::Info => format!("{} ₹{}  |  Served {}  |  Carry {}/{}\n{}", VADA_PAV.name, data.price(), data.served, p.count, data.capacity(), hint),
            Label::Upgrade(u) => match data.cost(u) {
                Some(cost) => format!("{} Lv {}\n₹{}", u.label(), data.level(u), cost),
                None => format!("{}\nMAX", u.label()),
            },
        };
        if t.0 != s { t.0 = s; }
    }
}

fn buttons(
    mut pressed: Query<(&Interaction, &Action), Changed<Interaction>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut data: ResMut<SaveData>,
    mut paused: ResMut<Paused>,
    mut armed: ResMut<ResetArmed>,
    mut menu: Query<&mut Visibility, With<PauseMenu>>,
    mut players: Query<&mut Player>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
) {
    let mut actions: Vec<Action> = pressed.iter_mut().filter(|x| *x.0 == Interaction::Pressed).map(|x| *x.1).collect();
    if keys.just_pressed(KeyCode::Escape) { actions.push(Action::Pause); }
    for (i, key) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4].into_iter().enumerate() {
        if keys.just_pressed(key) { actions.push(Action::Buy(Upgrade::ALL[i])); }
    }
    for action in actions {
        match action {
            Action::Buy(u) if !paused.0 => { data.buy(u); }
            Action::Buy(_) => {}
            Action::Pause => { paused.0 = !paused.0; armed.0 = false; }
            Action::Reset if armed.0 => {
                *data = SaveData { version: crate::save::VERSION, ..default() };
                if let Ok(mut p) = players.single_mut() { p.count = 0; }
                paused.0 = false;
                armed.0 = false;
            }
            Action::Reset => armed.0 = true,
        }
    }
    if keys.just_pressed(KeyCode::F11) {
        if let Ok(mut w) = window.single_mut() {
            w.mode = if w.mode == WindowMode::Windowed { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
        }
    }
    if let Ok(mut v) = menu.single_mut() {
        *v = if paused.0 { Visibility::Visible } else { Visibility::Hidden };
    }
}

fn movement(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Camera, &GlobalTransform)>,
    interactions: Query<&Interaction>,
    scale: Res<UiScale>,
    mut stick: ResMut<Stick>,
    mut input: ResMut<MoveInput>,
    mut parts: Query<(&mut Node, &mut Visibility, Has<StickBase>), Or<(With<StickBase>, With<StickKnob>)>>,
) {
    let axis = |neg: [KeyCode; 2], pos: [KeyCode; 2]| (keys.any_pressed(pos) as i32 - keys.any_pressed(neg) as i32) as f32;
    let mut v = Vec2::new(
        axis([KeyCode::KeyA, KeyCode::ArrowLeft], [KeyCode::KeyD, KeyCode::ArrowRight]),
        axis([KeyCode::KeyW, KeyCode::ArrowUp], [KeyCode::KeyS, KeyCode::ArrowDown]),
    );
    let on_ui = interactions.iter().any(|i| *i != Interaction::None);

    // Floating joystick: appears wherever a finger starts dragging.
    if let Some(t) = touches.iter_just_pressed().next() {
        if stick.0.is_none() && !on_ui { stick.0 = Some((t.id(), t.position())); }
    }
    let mut knob = None;
    if let Some((id, origin)) = stick.0 {
        match touches.get_pressed(id) {
            Some(t) => {
                let d = ((t.position() - origin) / (50.0 * scale.0)).clamp_length_max(1.0);
                if d.length() > 0.15 { v = d; }
                knob = Some((origin, origin + d * 50.0 * scale.0));
            }
            None => stick.0 = None,
        }
    }
    for (mut node, mut vis, base) in &mut parts {
        *vis = if knob.is_some() { Visibility::Visible } else { Visibility::Hidden };
        if let Some((o, k)) = knob {
            let (at, half) = if base { (o, 60.0) } else { (k, 28.0) };
            node.left = Val::Px(at.x / scale.0 - half);
            node.top = Val::Px(at.y / scale.0 - half);
        }
    }

    // Screen directions to ground directions for the angled camera.
    let Ok((cam, cam_tf)) = camera.single() else { return };
    let right = cam_tf.right().xz().normalize();
    let down = -cam_tf.forward().xz().normalize();
    input.dir = right * v.x + down * v.y;

    // Click to walk. Touches use the joystick instead.
    if mouse.just_pressed(MouseButton::Left) && !on_ui && stick.0.is_none() {
        if let Some(ray) = window.single().ok().and_then(|w| w.cursor_position()).and_then(|p| cam.viewport_to_world(cam_tf, p).ok()) {
            if let Some(d) = ray.intersect_plane(Vec3::ZERO, InfinitePlane3d::new(Vec3::Y)) {
                let hit = ray.get_point(d);
                input.target = Some(Vec2::new(hit.x, hit.z));
            }
        }
    }
}

fn floating_money(
    mut c: Commands,
    time: Res<Time>,
    font: Res<UiFont>,
    mut earned: EventReader<Earned>,
    camera: Query<(&Camera, &GlobalTransform)>,
    scale: Res<UiScale>,
    mut floats: Query<(Entity, &mut Float, &mut Node)>,
) {
    let Ok((cam, tf)) = camera.single() else { return };
    for e in earned.read() {
        if let Ok(at) = cam.world_to_viewport(tf, Vec3::new(CASH.x, 1.5, CASH.y)) {
            c.spawn((text(&font, format!("+₹{}", e.0), 30.0), Float(1.2),
                Node { position_type: PositionType::Absolute, left: Val::Px(at.x / scale.0), top: Val::Px(at.y / scale.0), ..default() }));
        }
    }
    for (entity, mut f, mut node) in &mut floats {
        f.0 -= time.delta_secs();
        if let Val::Px(y) = node.top { node.top = Val::Px(y - 50.0 * time.delta_secs()); }
        if f.0 <= 0.0 { c.entity(entity).despawn(); }
    }
}

pub struct UiPlugin;
impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Stick>()
            .init_resource::<ResetArmed>()
            .add_systems(Startup, setup)
            .add_systems(Update, (scale_ui, buttons, movement, refresh, floating_money).chain());
    }
}
