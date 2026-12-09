//! The pane render report is a delta, and the bridge keeps a persistent
//! last-known map of it: a report only carries the panes that changed, so the
//! map has to be merged into, never replaced - and an identical redraw has to
//! produce no event, or a plugin that redraws on every report feeds itself.

use super::WasmBridge;
use std::collections::HashMap;
use zellij_utils::data::{ClientId, PaneContents, PaneId, PaneRenderReport};

fn pane_contents(lines: &[&str]) -> PaneContents {
    PaneContents {
        viewport: lines.iter().map(|line| line.to_string()).collect(),
        ..Default::default()
    }
}

fn report_for(client_id: ClientId, pane_id: u32, contents: PaneContents) -> PaneRenderReport {
    let mut report = PaneRenderReport::default();
    report.add_pane_contents(&[client_id], PaneId::Terminal(pane_id), contents);
    report
}

fn changed_panes(
    report: &PaneRenderReport,
    previous: &PaneRenderReport,
) -> HashMap<ClientId, HashMap<PaneId, PaneContents>> {
    WasmBridge::get_changed_panes_per_client(
        &report.all_pane_contents,
        Some(&previous.all_pane_contents),
    )
}

#[test]
fn an_identical_redraw_produces_no_event() {
    let mut last_known = report_for(1, 1, pane_contents(&["one"]));
    let incoming = report_for(1, 1, pane_contents(&["one"]));

    let changed = changed_panes(&incoming, &last_known);
    assert!(
        changed.is_empty(),
        "unchanged contents are not an event, got {:?}",
        changed
    );

    // Merging is what keeps the comparison possible on the next report: the
    // pane is still in the last-known map even though this report added nothing.
    last_known.merge(incoming);
    let unchanged_again = report_for(1, 1, pane_contents(&["one"]));
    assert!(
        changed_panes(&unchanged_again, &last_known).is_empty(),
        "a pane the last report did not mention is still comparable"
    );
}

#[test]
fn changed_contents_produce_an_event() {
    let last_known = report_for(1, 1, pane_contents(&["one"]));
    let incoming = report_for(1, 1, pane_contents(&["two"]));

    let changed = changed_panes(&incoming, &last_known);
    assert_eq!(
        changed
            .get(&1)
            .map(|panes| panes.keys().copied().collect::<Vec<_>>()),
        Some(vec![PaneId::Terminal(1)]),
        "changed contents are an event"
    );
}

#[test]
fn a_pane_that_was_never_reported_reads_as_changed() {
    let last_known = report_for(1, 1, pane_contents(&["one"]));
    let incoming = report_for(1, 2, pane_contents(&["two"]));

    let changed = changed_panes(&incoming, &last_known);
    assert_eq!(
        changed
            .get(&1)
            .map(|panes| panes.keys().copied().collect::<Vec<_>>()),
        Some(vec![PaneId::Terminal(2)]),
        "a pane with no recorded contents is reported"
    );
}
