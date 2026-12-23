//! Link commands for the interface.

use std::path::PathBuf;
use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, State};

use super::{LinkState, Session, library};
use crate::benchmark::BenchState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkStatus {
    connected: bool,
    device: Option<String>,
    ram_bytes: u64,
    library: Option<String>,
}

fn status(app: &AppHandle, link: &LinkState) -> LinkStatus {
    let session = link.current();
    LinkStatus {
        connected: session.is_some(),
        device: session.as_ref().map(|s| s.device.clone()),
        ram_bytes: session.as_ref().map_or(0, |s| s.ram_bytes()),
        library: library::find(app).map(|folder| folder.to_string_lossy().into_owned()),
    }
}

#[tauri::command]
pub fn link_status(app: AppHandle, link: State<'_, LinkState>) -> LinkStatus {
    status(&app, &link)
}

#[tauri::command]
pub async fn link_connect(
    app: AppHandle,
    link: State<'_, LinkState>,
    device: String,
) -> Result<LinkStatus, String> {
    let device = device.trim().to_owned();
    if device.is_empty() {
        return Err("Type a device, such as fpga.".into());
    }
    let folder = library::find(&app).ok_or("Choose the folder that holds vmm.dll first.")?;
    if !link.begin_connect() {
        return Err("Already connecting.".into());
    }
    link.set(None);
    let opened =
        tauri::async_runtime::spawn_blocking(move || Session::open(&folder, &device)).await;
    link.end_connect();
    let session = opened.map_err(|e| e.to_string())??;
    link.set(Some(Arc::new(session)));
    Ok(status(&app, &link))
}

#[tauri::command]
pub fn link_disconnect(
    app: AppHandle,
    link: State<'_, LinkState>,
    bench: State<'_, BenchState>,
) -> LinkStatus {
    bench.stop_and_wait();
    link.set(None);
    status(&app, &link)
}

#[tauri::command]
pub fn link_choose_library(
    app: AppHandle,
    link: State<'_, LinkState>,
    folder: String,
) -> Result<LinkStatus, String> {
    let folder = PathBuf::from(folder);
    if !library::has_vmm(&folder) {
        return Err(format!("vmm.dll is not in {}.", folder.display()));
    }
    library::remember(&app, &folder)?;
    Ok(status(&app, &link))
}
