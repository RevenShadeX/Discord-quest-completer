use std::{collections::HashMap, process::{Child, Command}, sync::Mutex};
use tauri::State;

#[derive(Default)]
struct RunningGames(Mutex<HashMap<u32, Child>>);

#[tauri::command]
fn launch_game(executable: String, state: State<'_, RunningGames>) -> Result<u32, String> {
    let path = std::path::PathBuf::from(&executable);
    if !path.is_file() { return Err("The selected executable no longer exists.".into()); }
    let working_dir = path.parent().ok_or("Invalid executable path")?;
    let child = Command::new(&path).current_dir(working_dir).spawn().map_err(|e| format!("Could not launch game: {e}"))?;
    let pid = child.id();
    state.0.lock().map_err(|_| "Process state unavailable")?.insert(pid, child);
    Ok(pid)
}

#[tauri::command]
fn stop_game(pid: u32, state: State<'_, RunningGames>) -> Result<(), String> {
    let mut games = state.0.lock().map_err(|_| "Process state unavailable")?;
    let mut child = games.remove(&pid).ok_or("This process is not managed by the launcher.")?;
    child.kill().map_err(|e| format!("Could not stop game: {e}"))?;
    let _ = child.wait();
    Ok(())
}

#[tauri::command]
fn check_game(pid: u32, state: State<'_, RunningGames>) -> Result<bool, String> {
    let mut games = state.0.lock().map_err(|_| "Process state unavailable")?;
    if let Some(child) = games.get_mut(&pid) {
        match child.try_wait().map_err(|e| e.to_string())? { Some(_) => { games.remove(&pid); Ok(false) }, None => Ok(true) }
    } else { Ok(false) }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(RunningGames::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![launch_game, stop_game, check_game])
        .run(tauri::generate_context!())
        .expect("error while running RevenShadeX Quest Completer");
}
