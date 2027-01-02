//! A Material Group's board on the shared Schematic level (node graph plan
//! 3.6, #2548): `nodes/node_board_canvas.rs` in the rig's look, with the
//! user's navigation preset.
use super::schematic_canvas::{PresetNav, rig_style};
use crate::Operandi;
use crate::nodes::node_board_canvas::{BoardLook, board_canvas, board_style};
use crate::nodes::node_edit_ui::BoardAction;
use crate::nodes::schematic_level::level_style;
use eframe::egui::Ui;
use operandi_core::node_view_board::Board;
use operandi_core::shader_tree::{NodeId, ShaderTree};

impl Operandi {
    /// Draws `board`, the group's, and adds what its gestures ask for to
    /// `out`.
    pub(crate) fn group_board_canvas(
        &mut self,
        ui: &mut Ui,
        board: &Board,
        group: (&ShaderTree, NodeId),
        out: &mut Vec<BoardAction>,
    ) {
        let look = BoardLook {
            style: board_style(level_style(rig_style(ui), self.wire_spread_of())),
            nav: &PresetNav(&self.input_preferences),
        };
        board_canvas(ui, board, group, &look, &mut self.graph_window, out);
    }
}

#[cfg(test)]
#[path = "material_board_tests.rs"]
mod tests;
