//! awhare pulse: the Tauri app. This file only wires the domains together.

mod benchmark;
mod history;
mod link;
mod report;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(link::LinkState::default())
        .manage(benchmark::BenchState::default())
        .invoke_handler(tauri::generate_handler![
            link::commands::link_status,
            link::commands::link_connect,
            link::commands::link_disconnect,
            link::commands::link_choose_library,
            benchmark::commands::benchmark_start,
            benchmark::commands::benchmark_stop,
            history::commands::history_list,
            history::commands::history_clear,
            report::commands::report_save,
        ])
        .run(tauri::generate_context!())
        .expect("pulse failed to start");
}
