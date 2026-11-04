#![allow(dead_code)]

use super::pane_resizer_test_mock::{dim_pct, spec, MockPane};
use crate::os_input_output::{AsyncReader, ServerOsApi};
use crate::panes::tiled_panes::TiledPanes;
use crate::panes::PaneId;
use crate::tab::Pane;
use crate::thread_bus::ThreadSenders;
use crate::ClientId;
use interprocess::local_socket::Stream as LocalSocketStream;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;
use zellij_utils::{
    channels,
    data::{ModeInfo, Palette, Style},
    errors::prelude::*,
    input::command::{RunCommand, TerminalAction},
    input::layout::SplitDirection,
    input::options::PaneFrameStyle,
    ipc::{ClientToServerMsg, ServerToClientMsg},
    pane_size::{Dimension, PaneGeom, Size, SizeInPixels, Viewport},
};

#[derive(Clone)]
struct FakeInputOutput {}

impl ServerOsApi for FakeInputOutput {
    fn set_terminal_size_using_terminal_id(
        &self,
        _terminal_id: u32,
        _cols: u16,
        _rows: u16,
        _width_in_pixels: Option<u16>,
        _height_in_pixels: Option<u16>,
    ) -> Result<()> {
        Ok(())
    }
    fn spawn_terminal(
        &self,
        _file_to_open: TerminalAction,
        _quit_cb: Box<dyn Fn(PaneId, Option<i32>, RunCommand) + Send>,
        _default_editor: Option<PathBuf>,
    ) -> Result<(u32, Box<dyn AsyncReader>, Option<u32>)> {
        unimplemented!()
    }
    fn write_to_tty_stdin(&self, _id: u32, _buf: &[u8]) -> Result<usize> {
        unimplemented!()
    }
    fn tcdrain(&self, _id: u32) -> Result<()> {
        unimplemented!()
    }
    fn kill(&self, _pid: u32) -> Result<()> {
        unimplemented!()
    }
    fn force_kill(&self, _pid: u32) -> Result<()> {
        unimplemented!()
    }
    fn box_clone(&self) -> Box<dyn ServerOsApi> {
        Box::new((*self).clone())
    }
    fn send_to_client(&self, _client_id: ClientId, _msg: ServerToClientMsg) -> Result<()> {
        unimplemented!()
    }
    fn register_client(
        &mut self,
        _client_id: ClientId,
        _receiver: &zellij_utils::ipc::IpcReceiverWithContext<ClientToServerMsg>,
    ) -> Result<()> {
        unimplemented!()
    }
    fn register_client_with_reply(
        &mut self,
        _client_id: ClientId,
        _reply_stream: LocalSocketStream,
    ) -> Result<()> {
        unimplemented!()
    }
    fn remove_client(&mut self, _client_id: ClientId) -> Result<()> {
        unimplemented!()
    }
    fn load_palette(&self) -> Palette {
        unimplemented!()
    }
    fn get_cwd(&self, _pid: u32) -> Option<PathBuf> {
        unimplemented!()
    }
    fn write_to_file(&mut self, _contents: String, _filename: Option<String>) -> Result<()> {
        unimplemented!()
    }
    fn re_run_command_in_terminal(
        &self,
        _terminal_id: u32,
        _run_command: RunCommand,
        _quit_cb: Box<dyn Fn(PaneId, Option<i32>, RunCommand) + Send>,
    ) -> Result<(Box<dyn AsyncReader>, Option<u32>)> {
        unimplemented!()
    }
    fn clear_terminal_id(&self, _terminal_id: u32) -> Result<()> {
        unimplemented!()
    }
    fn send_sigint(&self, _pid: u32) -> Result<()> {
        unimplemented!()
    }
}

fn tiled_panes_with_panes(
    pane_specs: Vec<(u32, usize, usize, Dimension, Dimension)>,
) -> TiledPanes {
    let size = Size { cols: 80, rows: 10 };
    let viewport = Rc::new(RefCell::new(Viewport {
        x: 0,
        y: 0,
        rows: size.rows,
        cols: size.cols,
    }));
    let (mock_plugin_sender, _mock_plugin_receiver) = channels::unbounded();
    let mut senders = ThreadSenders::default().silently_fail_on_send();
    senders.replace_to_plugin(channels::SenderWithContext::new(mock_plugin_sender));

    let client_id = 1;
    let mut connected_clients_map = HashMap::new();
    connected_clients_map.insert(client_id, false);
    let connected_clients = Rc::new(RefCell::new(connected_clients_map));

    let connected_clients_set = Rc::new(RefCell::new(HashSet::from([client_id])));
    let mode_info = Rc::new(RefCell::new(HashMap::new()));

    let mut tiled_panes = TiledPanes::new(
        Rc::new(RefCell::new(size)),
        viewport,
        connected_clients_set,
        connected_clients,
        Rc::new(RefCell::new(HashMap::new())), // client_display_slots
        mode_info,
        Rc::new(RefCell::new(None::<SizeInPixels>)), // character_cell_size
        Rc::new(RefCell::new(false)),                // stacked_resize
        Rc::new(RefCell::new(HashMap::new())),       // reserved_top_rows
        Rc::new(RefCell::new(false)),                // fullscreen_covers_ui
        false,                                       // session_is_mirrored
        PaneFrameStyle::Full,
        ModeInfo::default().mode,
        Style::default(),
        Box::new(FakeInputOutput {}),
        senders,
    );
    for (id, x, y, cols, rows) in pane_specs {
        tiled_panes.panes.insert(
            PaneId::Terminal(id),
            Box::new(MockPane::from_spec(spec(id, x, y, cols, rows))),
        );
    }
    tiled_panes
}

fn two_column_panes() -> (TiledPanes, PaneId, PaneId) {
    let two_column_specs = |first_cols: f64, second_cols: f64| {
        vec![
            (1u32, 0usize, 0usize, dim_pct(first_cols, 40), dim_pct(100.0, 10)),
            (2u32, 40usize, 0usize, dim_pct(second_cols, 40), dim_pct(100.0, 10)),
        ]
    };
    let mut tiled_panes = tiled_panes_with_panes(two_column_specs(50.0, 50.0));
    (tiled_panes, PaneId::Terminal(1), PaneId::Terminal(2))
}

#[test]
pub fn set_pane_split_size_pins_pane_and_shrinks_neighbor() {
    let (mut tiled_panes, first, second) = two_column_panes();
    tiled_panes
        .set_pane_split_size(first, 30)
        .expect("failed to set split size");

    let first_geom = tiled_panes.panes[&first].current_geom();
    assert_eq!(
        first_geom.cols.as_usize(),
        30,
        "pinned pane did not receive the requested split size: {:?}",
        first_geom
    );
    assert_eq!(first_geom.x, 0);
    let second_geom = tiled_panes.panes[&second].current_geom();
    assert_eq!(
        second_geom.cols.as_usize(),
        50,
        "resizing neighbor did not absorb the remaining space: {:?}",
        second_geom
    );
    assert_eq!(second_geom.x, 30);
}

#[test]
pub fn pinned_pane_survives_relayout() {
    let (mut tiled_panes, first, _second) = two_column_panes();
    tiled_panes
        .set_pane_split_size(first, 20)
        .expect("failed to set split size");
    // a relayout of the tab must not disturb the pinned pane: it keeps its fixed size
    // while the flexible pane(s) share the remaining space
    tiled_panes.relayout(SplitDirection::Horizontal);
    let first_geom = tiled_panes.panes[&first].current_geom();
    assert_eq!(
        first_geom.cols.as_usize(),
        20,
        "the pinned pane changed size during relayout: {:?}",
        first_geom
    );
    assert!(first_geom.cols.is_fixed());
}

#[test]
pub fn set_pane_split_size_reverts_when_unsatisfiable() {
    let (mut tiled_panes, first, second) = two_column_panes();
    // 79 columns would leave the neighbor 1 column wide - below MIN_TERMINAL_WIDTH (5)
    let result = tiled_panes.set_pane_split_size(first, 79);
    assert!(
        result.is_err(),
        "an unsatisfiable split size should not succeed: {:?}",
        result
    );
    let first_geom = tiled_panes.panes[&first].current_geom();
    assert_eq!(first_geom.cols.as_usize(), 40, "pane was not reverted");
    assert!(
        !first_geom.cols.is_fixed(),
        "the reverted pane must not keep a fixed constraint"
    );
    let second_geom = tiled_panes.panes[&second].current_geom();
    assert_eq!(second_geom.cols.as_usize(), 40);
}

#[test]
pub fn set_pane_split_size_fails_for_missing_pane() {
    let (mut tiled_panes, _first, _second) = two_column_panes();
    let result = tiled_panes.set_pane_split_size(PaneId::Terminal(999), 30);
    assert!(result.is_err());
}