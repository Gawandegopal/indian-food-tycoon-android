use bevy::{prelude::*, time::TimeUpdateStrategy};
use indian_food_tycoon::{economy::*, game::*, save};
use std::time::Duration;

#[test]
fn upgrades_cost_more_and_need_money() {
    let mut d = SaveData { money: 100, ..Default::default() };
    assert_eq!(d.cost(Upgrade::Speed), Some(60));
    assert!(d.buy(Upgrade::Speed));
    assert_eq!((d.money, d.cost(Upgrade::Speed)), (40, Some(96)));
    assert!(!d.buy(Upgrade::Speed));
}

#[test]
fn corrupted_save_recovers_from_backup() {
    let dir = std::env::temp_dir().join(format!("ift-test-{}", std::process::id()));
    let path = dir.join("save.json");
    let data = SaveData { money: 500, ..Default::default() };
    save::store(&path, &data).unwrap();
    save::store(&path, &data).unwrap();
    std::fs::write(&path, "{broken").unwrap();
    assert_eq!(save::load(&path).money, 500);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn walls_and_counters_block() {
    assert!(blocked(COUNTER) && blocked(Vec2::new(20.0, 0.0)) && !blocked(SERVE_SPOT));
}

/// Runs the real systems and moves the player between stations until money is banked.
#[test]
fn full_loop_cook_serve_collect() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GamePlugin))
        .insert_resource(SaveData::default())
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)));
    let go = |app: &mut App, spot: Vec2, seconds: u32| {
        let mut q = app.world_mut().query_filtered::<&mut Pos, With<Player>>();
        for mut p in q.iter_mut(app.world_mut()) { p.0 = spot; }
        for _ in 0..seconds * 20 { app.update(); }
    };
    app.update();
    go(&mut app, Vec2::new(-5.0, -1.3), 2); // pantry
    go(&mut app, Vec2::new(0.0, -2.3), 1); // drop at stove
    go(&mut app, Vec2::new(5.0, -4.0), 12); // wait for cooking
    go(&mut app, Vec2::new(0.0, -2.3), 2); // pick up food
    go(&mut app, SERVE_SPOT, 12); // serve
    go(&mut app, Vec2::new(5.0, -4.0), 15); // customers eat and pay
    go(&mut app, CASH + Vec2::new(0.0, 0.9), 1);
    let d = app.world().resource::<SaveData>();
    assert!(d.served >= 3, "served {}", d.served);
    assert!(d.money >= 40, "money {}", d.money);
}

#[test]
fn hiring_staff_costs_money_once() {
    let mut d = SaveData { money: 600, ..Default::default() };
    assert!(d.hire(1));
    assert_eq!(d.money, 250);
    assert!(!d.hire(1), "cannot hire the same worker twice");
    assert!(d.hire(0));
    assert_eq!((d.money, d.hired), (50, [true, true]));
    let mut broke = SaveData { money: 100, ..Default::default() };
    assert!(!broke.hire(0) && !broke.hire(1) && broke.money == 100 && broke.hired == [false, false]);
}

#[test]
fn hired_staff_serve_and_collect() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, GamePlugin))
        .insert_resource(SaveData { hired: [true, true], ready: 6, ..Default::default() })
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)));
    for _ in 0..20 * 60 { app.update(); }
    let d = app.world().resource::<SaveData>();
    assert!(d.served >= 6 && d.money >= 80, "served {} money {}", d.served, d.money);
}
