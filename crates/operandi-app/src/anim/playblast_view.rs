//! Which view a playblast records.
//!
//! It takes its pictures from the window, at the active view's place. The
//! active panel can be a UV view or a kit's view, so a 3D view on screen is
//! made the active one first; with none there is nothing to record.

use crate::*;
use egui_tiles::{Container, Tile};
use operandi_layout::Pane;

impl Operandi {
    /// Makes a 3D view the active one for a playblast, or says why it can't.
    pub(super) fn ready_playblast_view(&mut self, alpha: bool) -> std::result::Result<(), String> {
        // A transparent playblast reads the view's own picture, so a view in
        // a floating window will do.
        let floating = alpha
            && self.views.viewports().contains(&self.active_view)
            && !self.is_uv_view(self.active_view);
        if !floating && !self.records_view(self.active_view) {
            let shown = self.views.group_viewports(None).into_iter();
            let view = shown
                .filter(|v| self.records_view(*v))
                .min()
                .ok_or("it records a 3D view, and none is open. Show one and try again")?;
            self.activate_view(view);
        }
        if alpha {
            self.alpha_view_gpu(self.active_view)?;
        }
        Ok(())
    }

    /// Whether `view` is a 3D view the main window shows, not one behind a
    /// tab or a maximised view. Read from the layout, not from what was last
    /// drawn, so a script can change the layout and record at once.
    pub(super) fn records_view(&self, view: u32) -> bool {
        if self.is_uv_view(view) || !self.views.group_viewports(None).contains(&view) {
            return false;
        }
        if let Some(alone) = self.views.maximized_in(None) {
            return alone == view;
        }
        let tiles = &self.views.main.tiles;
        let mut at = tiles.find_pane(&Pane::Viewport(view));
        while let Some(tile) = at {
            let parent = tiles.parent_of(tile);
            if let Some(Tile::Container(Container::Tabs(tabs))) = parent.and_then(|p| tiles.get(p))
                && tabs.active != Some(tile)
            {
                return false;
            }
            at = parent;
        }
        true
    }
}
