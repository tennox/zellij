pub use super::generated_api::api::{
    action::{
        NameAndValue as ProtobufNameAndValue, PluginConfiguration as ProtobufPluginConfiguration,
    },
    shared_plugin::{
        EventContext as ProtobufEventContext, RenderKind as ProtobufRenderKind,
        RenderRequest as ProtobufRenderRequest, Slot as ProtobufSlot, SlotKind as ProtobufSlotKind,
    },
};
use crate::data::{EventContext, PaneId, RenderResponse, Slot, SlotKind};

use std::collections::BTreeMap;
use std::convert::TryFrom;

impl From<EventContext> for ProtobufEventContext {
    fn from(context: EventContext) -> Self {
        let caller_pane = context.caller_pane_id.map(|caller_pane_id| match caller_pane_id {
            PaneId::Terminal(terminal_id) => super::generated_api::api::shared_plugin::event_context::CallerPane::CallerTerminalPaneId(terminal_id),
            PaneId::Plugin(plugin_id) => super::generated_api::api::shared_plugin::event_context::CallerPane::CallerPluginPaneId(plugin_id),
        });
        ProtobufEventContext {
            slot_id: context.slot_id,
            client_id: context.client_id,
            caller_pane,
            caller_tab_id: context.caller_tab_id.map(|caller_tab_id| caller_tab_id as u32),
        }
    }
}

impl From<ProtobufEventContext> for EventContext {
    fn from(context: ProtobufEventContext) -> Self {
        let caller_pane_id = context.caller_pane.map(|caller_pane| match caller_pane {
            super::generated_api::api::shared_plugin::event_context::CallerPane::CallerTerminalPaneId(terminal_id) => {
                PaneId::Terminal(terminal_id)
            },
            super::generated_api::api::shared_plugin::event_context::CallerPane::CallerPluginPaneId(plugin_id) => {
                PaneId::Plugin(plugin_id)
            },
        });
        EventContext {
            slot_id: context.slot_id,
            client_id: context.client_id,
            caller_pane_id,
            caller_tab_id: context.caller_tab_id.map(|caller_tab_id| caller_tab_id as usize),
        }
    }
}

impl From<Slot> for ProtobufSlot {
    fn from(slot: Slot) -> Self {
        let kind = match slot.kind {
            SlotKind::Pane => ProtobufSlotKind::Pane,
            SlotKind::Background => ProtobufSlotKind::Background,
        };
        ProtobufSlot {
            id: slot.id,
            kind: kind as i32,
            configuration: Some(ProtobufPluginConfiguration {
                name_and_value: slot
                    .configuration
                    .into_iter()
                    .map(|(name, value)| ProtobufNameAndValue { name, value })
                    .collect(),
            }),
        }
    }
}

impl From<ProtobufSlot> for Slot {
    fn from(slot: ProtobufSlot) -> Self {
        let kind = match ProtobufSlotKind::try_from(slot.kind) {
            Ok(ProtobufSlotKind::Background) => SlotKind::Background,
            _ => SlotKind::Pane,
        };
        let configuration = slot
            .configuration
            .as_ref()
            .and_then(|c| BTreeMap::try_from(c).ok())
            .unwrap_or_default();
        Slot {
            id: slot.id,
            kind,
            configuration,
        }
    }
}

impl From<RenderResponse> for ProtobufRenderRequest {
    fn from(render: RenderResponse) -> Self {
        match render {
            RenderResponse::Nothing => ProtobufRenderRequest {
                kind: ProtobufRenderKind::Nothing as i32,
                client_id: None,
                slot_ids: vec![],
            },
            RenderResponse::All => ProtobufRenderRequest {
                kind: ProtobufRenderKind::All as i32,
                client_id: None,
                slot_ids: vec![],
            },
            RenderResponse::Client(client_id) => ProtobufRenderRequest {
                kind: ProtobufRenderKind::Client as i32,
                client_id: Some(client_id),
                slot_ids: vec![],
            },
            RenderResponse::Slots(slot_ids) => ProtobufRenderRequest {
                kind: ProtobufRenderKind::Slots as i32,
                client_id: None,
                slot_ids,
            },
        }
    }
}

impl From<ProtobufRenderRequest> for RenderResponse {
    fn from(request: ProtobufRenderRequest) -> Self {
        match ProtobufRenderKind::try_from(request.kind) {
            Ok(ProtobufRenderKind::All) => RenderResponse::All,
            Ok(ProtobufRenderKind::Client) => match request.client_id {
                Some(client_id) => RenderResponse::Client(client_id),
                None => RenderResponse::All,
            },
            Ok(ProtobufRenderKind::Slots) => RenderResponse::Slots(request.slot_ids),
            _ => RenderResponse::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_context_caller_identity_roundtrip() {
        let all_flavors = vec![
            EventContext::default(),
            EventContext {
                slot_id: Some(15),
                client_id: Some(1),
                ..Default::default()
            },
            EventContext {
                caller_pane_id: Some(PaneId::Terminal(22)),
                caller_tab_id: Some(3),
                ..Default::default()
            },
            EventContext {
                caller_pane_id: Some(PaneId::Plugin(7)),
                ..Default::default()
            },
            EventContext {
                slot_id: Some(2),
                client_id: Some(5),
                caller_pane_id: Some(PaneId::Plugin(9)),
                caller_tab_id: Some(11),
            },
        ];
        for context in all_flavors {
            let encoded: ProtobufEventContext = context.into();
            let mut encoded_bytes = Vec::new();
            use prost::Message;
            encoded.encode(&mut encoded_bytes).unwrap();
            let decoded = ProtobufEventContext::decode(encoded_bytes.as_slice()).unwrap();
            let restored: EventContext = decoded.into();
            assert_eq!(restored, context);
        }
    }
}
