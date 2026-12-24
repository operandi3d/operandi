//! The data of kit items' ray marched drawings (`Scene::kit_drawings`):
//! a surface a kit describes as WGSL distance functions, which the app
//! marches per pixel (`graphics/kit_raymarch_gpu.rs`). Kits set it
//! through `kits/kit_drawings.rs` (`operandi.kit_draw`); see
//! docs/guide/src/kits/drawing.md.
//!
//! Display state, like `Scene::smoke_files`: never saved, never compared
//! and never undone.
use crate::Result;
use glam::DVec3;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The longest shader text a drawing may carry, in bytes (1 MiB). A safety
/// budget, not a hardware limit: qkSDF's generator writes about 1.4 KB
/// per shape (9.7 KB for its 7-shape test scene), so this holds some 700
/// shapes, while a runaway kit can't hand naga and the driver megabytes
/// of text to compile.
pub const SHADER_MOST: usize = 1 << 20;

/// The most numbers a drawing's params may hold (4 Mi floats, 16 MiB).
/// wgpu's default `max_storage_buffer_binding_size` is 128 MiB, the
/// WebGPU minimum every adapter must offer, so 16 MiB binds everywhere
/// with room to spare; it also holds one 160³ distance grid (a qkSDF
/// Mesh shape) with its other numbers.
pub const PARAMS_MOST: usize = 1 << 22;

/// One kit item's drawing.
#[derive(Clone, Debug, PartialEq)]
pub struct KitDrawing {
    /// WGSL defining `kit_map` and `kit_dist` (the contract is in the
    /// app's `kit_raymarch_gpu.rs`). Shared by text: items with the same
    /// text share one compiled pipeline.
    pub shader: Arc<str>,
    /// The numbers the shader reads as `kit_params` (vec4s; a multiple
    /// of 4). Changing them never recompiles.
    pub params: Arc<Vec<f32>>,
    /// The box that is marched, `[min, max]` in the item's space.
    pub bounds: [DVec3; 2],
    /// Don't draw the item's own box glyph.
    pub hide_box: bool,
    /// Counts every change, so the app uploads params only when they
    /// changed.
    pub revision: u64,
    /// When it last changed after it first showed (None until then), so
    /// the view can draw it coarser while it changes.
    pub changed: Option<std::time::Instant>,
}

impl KitDrawing {
    /// A drawing with its values checked: a shader within the size limit,
    /// params a multiple of 4 and finite, bounds finite with min <= max.
    pub fn new(
        shader: &str,
        params: Vec<f32>,
        bounds: [[f64; 3]; 2],
        hide_box: bool,
    ) -> Result<Self> {
        let bounds = bounds.map(DVec3::from_array);
        if shader.trim().is_empty() {
            return Err("A kit drawing needs a shader".into());
        }
        if shader.len() > SHADER_MOST {
            return Err(format!(
                "A kit drawing's shader may be at most {SHADER_MOST} bytes"
            ));
        }
        check_params(&params)?;
        check_bounds(bounds)?;
        Ok(Self {
            shader: Arc::from(shader),
            params: Arc::new(params),
            bounds,
            hide_box,
            revision: 0,
            changed: None,
        })
    }
}

fn check_params(params: &[f32]) -> Result<()> {
    if !params.len().is_multiple_of(4) {
        return Err(format!(
            "params hold vec4s: {} numbers is not a multiple of 4",
            params.len()
        ));
    }
    if params.len() > PARAMS_MOST {
        return Err(format!("params may hold at most {PARAMS_MOST} numbers"));
    }
    if let Some(i) = params.iter().position(|v| !v.is_finite()) {
        return Err(format!("params[{i}] is not a finite number"));
    }
    Ok(())
}

fn check_bounds(b: [DVec3; 2]) -> Result<()> {
    if !b[0].is_finite() || !b[1].is_finite() || b[0].cmpgt(b[1]).any() {
        return Err("bounds are [min, max] with finite numbers and min <= max on each axis".into());
    }
    Ok(())
}

/// Every kit item's drawing, by item id. Shared by scene copies, equal to
/// any other (display state, like `SmokeFiles`).
#[derive(Clone, Default)]
pub struct KitDrawings(Arc<BTreeMap<u64, KitDrawing>>);

impl KitDrawings {
    pub fn get(&self, item: u64) -> Option<&KitDrawing> {
        self.0.get(&item)
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn iter(&self) -> impl Iterator<Item = (u64, &KitDrawing)> + '_ {
        self.0.iter().map(|(&id, d)| (id, d))
    }
    /// Sets (Some) or clears (None) `item`'s drawing.
    pub fn set(&mut self, item: u64, drawing: Option<KitDrawing>) {
        let map = Arc::make_mut(&mut self.0);
        match drawing {
            Some(mut d) => {
                if let Some(old) = map.get(&item) {
                    d.revision = old.revision + 1;
                    d.changed = Some(std::time::Instant::now());
                } else {
                    d.revision = 1;
                }
                map.insert(item, d);
            }
            None => {
                map.remove(&item);
            }
        }
    }
    /// New params for `item`'s drawing, keeping its shader and bounds.
    pub fn set_params(&mut self, item: u64, params: Vec<f32>) -> Result<()> {
        check_params(&params)?;
        let map = Arc::make_mut(&mut self.0);
        let d = map
            .get_mut(&item)
            .ok_or("This item has no drawing yet: give a shader first")?;
        d.params = Arc::new(params);
        d.revision += 1;
        d.changed = Some(std::time::Instant::now());
        Ok(())
    }
    /// Forgets the drawings of items no longer in `keep`.
    pub fn retain(&mut self, keep: impl Fn(u64) -> bool) {
        if self.0.keys().all(|&id| keep(id)) {
            return;
        }
        Arc::make_mut(&mut self.0).retain(|&id, _| keep(id));
    }
}

impl PartialEq for KitDrawings {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl std::fmt::Debug for KitDrawings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "KitDrawings({})", self.0.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> [[f64; 3]; 2] {
        [[-1.; 3], [1.; 3]]
    }

    #[test]
    fn values_are_checked() {
        assert!(KitDrawing::new("", vec![], bounds(), false).is_err());
        assert!(KitDrawing::new("fn x() {}", vec![1., 2., 3.], bounds(), false).is_err());
        assert!(KitDrawing::new("fn x() {}", vec![f32::NAN, 0., 0., 0.], bounds(), false).is_err());
        assert!(KitDrawing::new("fn x() {}", vec![], [[1.; 3], [0.; 3]], false).is_err());
        assert!(KitDrawing::new("fn x() {}", vec![0.; 8], bounds(), true).is_ok());
    }

    #[test]
    fn revisions_count_changes_and_copies_are_equal() {
        let mut d = KitDrawings::default();
        d.set(
            3,
            Some(KitDrawing::new("fn x() {}", vec![], bounds(), false).unwrap()),
        );
        assert_eq!(d.get(3).unwrap().revision, 1);
        assert!(
            d.get(3).unwrap().changed.is_none(),
            "a new drawing isn't a change"
        );
        d.set_params(3, vec![1.; 4]).unwrap();
        assert_eq!(d.get(3).unwrap().revision, 2);
        assert!(d.get(3).unwrap().changed.is_some());
        assert!(d.set_params(4, vec![]).is_err(), "no drawing to change");
        assert!(d.set_params(3, vec![1.; 3]).is_err());
        assert!(d == KitDrawings::default(), "display state never compares");
        d.retain(|id| id != 3);
        assert!(d.is_empty());
    }
}
