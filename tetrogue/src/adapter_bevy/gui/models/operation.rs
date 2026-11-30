use crate::adapter_bevy::core::models::last_operation::LastOperation;
use bevy::prelude::Component;

/// 操作中のミノの、最後の操作。T-Spin の判定に使う。新しいミノが出るたびに消える。
/// 記録と消去は、動かす system(`shift_system`・`rotate_system`・`gravity_system`)と、
/// ミノが出たあとの書き戻し(`apply_turn`)が行う。
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiOperation(pub LastOperation);

impl From<LastOperation> for GuiOperation {
    fn from(operation: LastOperation) -> Self {
        Self(operation)
    }
}
