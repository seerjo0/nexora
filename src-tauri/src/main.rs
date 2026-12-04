// Nexora — entrada Windows. GUI sem console.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    nexora_lib::run();
}
