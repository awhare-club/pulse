//! Clicking through the screens the way a member would, checking the state each click leaves.
//! No device and no GPU: these run in plain `cargo test`.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::header::{self, Tab};
use crate::benchmark::{Bench, test_view};
use crate::history::{History, Run, history_view};
use crate::link::Link;
use crate::results::format;

const NOW: u64 = 1_797_984_000_000;

struct Window {
    tab: Tab,
    link: Link,
    bench: Bench,
    history: History,
    connected: bool,
}

fn window(runs: Vec<Run>, connected: bool) -> Harness<'static, Window> {
    let window = Window {
        tab: Tab::Test,
        link: Link::offline(None),
        bench: Bench::default(),
        history: History { runs, open: None, confirming: false, error: None },
        connected,
    };
    let mut harness = Harness::builder().with_size([1040.0, 720.0]).build_ui_state(
        |ui, w: &mut Window| {
            crate::ui::theme::apply(ui.ctx());
            header::show(ui, &mut w.tab, &w.link);
            match w.tab {
                Tab::Test => test_view::layout(ui, &mut w.link, &mut w.bench, &w.history, w.connected),
                Tab::History => history_view::show(ui, &mut w.history),
            }
        },
        window,
    );
    harness.run();
    harness
}

#[test]
fn presets_and_sizes_change_the_plan() {
    let mut h = window(vec![], true);
    h.get_by_label("Quick").click();
    h.run();
    assert_eq!(h.state().bench.plan.sizes, vec![4096, 65536, 1048576]);
    assert_eq!(h.state().bench.plan.seconds_per_size, 3);

    h.get_by_label("16 KiB").click();
    h.run();
    assert_eq!(h.state().bench.plan.sizes, vec![4096, 16384, 65536, 1048576], "added in size order");

    h.get_by_label("4 KiB").click();
    h.run();
    assert_eq!(h.state().bench.plan.sizes, vec![16384, 65536, 1048576]);
}

#[test]
fn the_last_size_cannot_be_turned_off() {
    let mut h = window(vec![], true);
    h.state_mut().bench.plan.sizes = vec![65536];
    h.run();
    h.get_by_label("64 KiB").click();
    h.run();
    assert_eq!(h.state().bench.plan.sizes, vec![65536]);
}

#[test]
fn tabs_switch_screens() {
    let mut h = window(vec![Run::sample(NOW, 1.0)], false);
    assert!(h.query_by_label("Connect the DMA card").is_some());
    h.get_by_label("History").click();
    h.run();
    assert!(h.state().tab == Tab::History);
    assert!(h.query_by_label("Clear history").is_some());
}

#[test]
fn history_opens_a_run_and_asks_before_clearing() {
    let older = Run::sample(NOW - 86_400_000, 0.9);
    let mut h = window(vec![Run::sample(NOW, 1.0), older.clone()], false);
    h.get_by_label("History").click();
    h.run();

    h.get_by_label(&format::date(older.started_at)).click();
    h.run();
    assert_eq!(h.state().history.open.as_deref(), Some(older.id.as_str()));

    // The first click only asks; the runs stay. (The second click would clear the real file.)
    h.get_by_label("Clear history").click();
    h.run();
    assert!(h.state().history.confirming);
    assert_eq!(h.state().history.runs.len(), 2);
    assert!(h.query_by_label("Click again to clear").is_some());
}
