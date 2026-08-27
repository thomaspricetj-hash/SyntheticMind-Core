use master_tree_core::{NodeId, Node, Payload};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DeltaOp {
    UpdatePayload {
        node: NodeId,
        new_payload: Payload,
    },
    AddChild {
        parent: NodeId,
        child: Node,
    },
    RemoveNode {
        node: NodeId,
    },
    RedirectEdge {
        from: NodeId,
        old_target: NodeId,
        new_target: NodeId,
    },
}
