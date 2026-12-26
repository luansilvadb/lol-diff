//! LoL Diff's native side. The app logic and UI run in the webview (src/); Rust does what
//! the webview cannot: the League client connection with its self-signed certificate, the
//! in-game widget window, Windows calls, app updates, and file access limited to the app's data
//! folders.

mod commands;
mod database;
mod engine;
mod error;
mod lcu;
mod setup;
mod storage;
mod updater;
mod window;

use commands::{client, database as base, dev, engine as screens, files, update, widget};

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| Ok(setup::setup(app)?))
        .on_window_event(setup::on_window_event)
        .invoke_handler(tauri::generate_handler![
            client::lcu_start, client::lcu_status, client::lcu_request, client::live_game_data,
            base::database_load, base::database_status,
            screens::engine_history, screens::engine_draft, screens::engine_focus, screens::engine_champion, screens::engine_match,
            screens::engine_loading, screens::engine_roles, screens::engine_why,
            files::data_read_text, files::data_write_text, files::data_exists, files::data_rename, files::data_remove,
            files::data_list, files::data_modified,
            widget::overlay_apply, widget::overlay_place, widget::overlay_resize, widget::overlay_scale, widget::overlay_reload,
            update::update_check, update::update_download, update::update_install,
            dev::dev_options,
        ])
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|_, _| {}),
        Err(e) => eprintln!("LoL Diff failed to start: {e}"),
    }
}
