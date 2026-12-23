//! Saving a run as CSV or JSON, to a file the member picks.

use super::csv;
use crate::history::Run;

/// None when the member cancels the dialog.
pub fn export(run: &Run) -> Option<Result<(), String>> {
    let stamp = super::format::date(run.started_at).replace([' ', ','], "").replace(':', "");
    let path = rfd::FileDialog::new()
        .set_title("Export run")
        .set_file_name(format!("pulse-{stamp}.csv"))
        .add_filter("CSV", &["csv"])
        .add_filter("JSON", &["json"])
        .save_file()?;
    let is_json = path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
    let text = if is_json { serde_json::to_string_pretty(run).map_err(|e| e.to_string()) } else { Ok(csv::write(run)) };
    Some(
        text.and_then(|text| {
            std::fs::write(&path, text).map_err(|e| format!("Could not save {}: {e}", path.display()))
        }),
    )
}
