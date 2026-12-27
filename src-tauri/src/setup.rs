//! Start-up: the data folder, managed state, the asset scope for database icons and both
//! windows. Closing the main window ends the app, widget included.

use std::sync::Arc;
use std::thread;

use tauri::{App, Manager, Window, WindowEvent};

use crate::database::{self, GameData};
use crate::engine::EngineHost;
use crate::error::Result;
use crate::lcu::connection::LcuConnection;
use crate::lcu::live::LiveClient;
use crate::storage::paths::DataPaths;
use crate::updater::Updater;
use crate::window::overlay::{self, Overlay};
use crate::window::{fatal, main_window, tracker};

pub fn setup(app: &mut App) -> Result<()> {
    let handle = app.handle().clone();
    let paths = match DataPaths::new(&handle) {
        Ok(paths) => paths,
        Err(e) => {
            // The chosen language is in the settings, which cannot be read here: show both.
            fatal::show(&format!(
                "O LoL Diff guarda os dados em %AppData%\\LoL Diff, mas não consegue gravar nesta pasta:\n{e}\n\
                 Verifique as permissões da pasta e se o antivírus não está bloqueando o programa.\n\n\
                 LoL Diff keeps its data in %AppData%\\LoL Diff, but cannot write to that folder.\n\
                 Check the folder's permissions and whether an antivirus is blocking the program."
            ));
            std::process::exit(1);
        }
    };
    // Database icons are shown straight from disk through the asset protocol.
    let scope = handle.asset_protocol_scope();
    scope.allow_directory(paths.root.join(database::FOLDER), true)?;
    scope.allow_directory(&paths.bundled, true)?;
    let webview = paths.webview();
    // Before the windows: it removes old releases and picks the base they will ask for.
    app.manage(database::start(handle.clone(), paths.root.clone(), paths.bundled.clone()));
    app.manage(EngineHost::new(&paths.root, handle.package_info().version.to_string()));
    let reading = handle.clone();
    // Apart, because the windows do not wait for it.
    thread::spawn(move || reading.state::<EngineHost>().read_ahead(&reading.state::<Arc<GameData>>()));
    app.manage(paths);
    app.manage(LcuConnection::new()?);
    app.manage(LiveClient::new()?);
    app.manage(Overlay::default());
    app.manage(Updater::default());
    // Widget first: creating a WebView2 keeps handling messages, so a main page that already
    // exists would run and call the widget commands before the widget window does.
    overlay::create(&handle, &webview)?;
    main_window::create(&handle, &webview)?;
    tracker::spawn(handle);
    Ok(())
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if window.label() == main_window::LABEL && matches!(event, WindowEvent::Destroyed) {
        window.app_handle().exit(0);
    }
}
