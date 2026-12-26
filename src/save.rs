use crate::economy::SaveData;
use bevy::{app::AppExit, prelude::*, window::WindowFocused};
use std::{fs, io, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

pub const VERSION: u32 = 1;

#[derive(Resource)]
pub struct SavePath(pub PathBuf);

pub fn save_path() -> PathBuf {
    #[cfg(target_os = "android")]
    let base = bevy::window::ANDROID_APP.get().and_then(|a| a.internal_data_path());
    #[cfg(not(target_os = "android"))]
    let base = dirs::data_dir().map(|d| d.join("IndianFoodTycoon"));
    base.unwrap_or_else(|| PathBuf::from(".")).join("save.json")
}

fn read(path: &Path) -> Option<SaveData> {
    let mut d: SaveData = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
    // Migration: version 0 files (no version field) only need stamping.
    d.version = VERSION;
    for l in &mut d.levels { *l = (*l).min(crate::economy::MAX_LEVEL); }
    Some(d)
}

/// Loads the save, falling back to the backup if the main file is missing or damaged.
pub fn load(path: &Path) -> SaveData {
    read(path)
        .or_else(|| read(&path.with_extension("bak")))
        .unwrap_or(SaveData { version: VERSION, ..default() })
}

/// Writes to a temporary file first, so a crash cannot leave half a save.
pub fn store(path: &Path, data: &SaveData) -> io::Result<()> {
    if let Some(dir) = path.parent() { fs::create_dir_all(dir)?; }
    let mut d = data.clone();
    d.version = VERSION;
    d.last_session = SystemTime::now().duration_since(UNIX_EPOCH).map(|t| t.as_secs()).unwrap_or(0);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(&d)?)?;
    // Keep the previous good file as the backup.
    if read(path).is_some() { fs::copy(path, path.with_extension("bak"))?; }
    fs::rename(tmp, path)
}

pub struct AutoSavePlugin;
impl Plugin for AutoSavePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Last, autosave);
    }
}

/// Saves every 5 s, on F5, on exit, and when the app loses focus or is backgrounded.
fn autosave(
    time: Res<Time<Real>>,
    mut timer: Local<f32>,
    keys: Res<ButtonInput<KeyCode>>,
    mut exit: EventReader<AppExit>,
    mut focus: EventReader<WindowFocused>,
    data: Res<SaveData>,
    path: Res<SavePath>,
) {
    *timer += time.delta_secs();
    let lost_focus = focus.read().any(|f| !f.focused);
    if *timer >= 5.0 || keys.just_pressed(KeyCode::F5) || exit.read().count() > 0 || lost_focus {
        *timer = 0.0;
        if let Err(e) = store(&path.0, &data) { warn!("Could not save: {e}"); }
    }
}
