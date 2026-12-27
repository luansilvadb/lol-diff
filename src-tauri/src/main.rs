// No console window next to the app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    // Must stay first: the installer and updater start the program with their own arguments, and
    // a downloaded update is applied here. Either may end or restart the process.
    velopack::VelopackApp::build().run();
    loldiff_lib::run();
}
