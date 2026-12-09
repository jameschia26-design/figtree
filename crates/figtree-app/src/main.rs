// A release build on Windows is a GUI program: without this the app opens a
// console window behind its own window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    figtree_app::main()
}
