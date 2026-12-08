//! Playblast with a transparent background (#807).
//!
//! The 3D view draws into its own picture on the graphics card, cleared
//! to transparent; the window shows it over the view's background. A
//! transparent playblast reads that picture straight back, with the grid
//! and the sky left out of the recorded view. The
//! picture's colours are multiplied by their alpha (see-through blending
//! over a clear background); the PNG gets them divided back out.

use crate::*;

impl Operandi {
    /// Leave the grid and sky out of the view the playblast records.
    pub(crate) fn playblast_clear(&self) -> bool {
        self.anim_ui
            .job
            .as_ref()
            .is_some_and(|job| job.alpha && job.view == self.drawing_view)
    }

    /// The next capture must come from a 3D view that drew the requested
    /// frame, even if the active view changed or the layout hid this one.
    pub(crate) fn note_playblast_view_draw(&mut self, view: u32, pixels_per_point: f32) {
        if let Some(job) = self.anim_ui.job.as_mut()
            && job.alpha
            && job.view == view
        {
            job.alpha_draw = self.view_rects.get(&view).map(|&r| (r, pixels_per_point));
        }
    }

    /// The recorded view's own picture with its crop coordinates.
    pub(crate) fn playblast_view_picture(
        &self,
        job: &anim_ui::Job,
    ) -> std::result::Result<(std::sync::Arc<egui::ColorImage>, Rect, Pos2, f32), String> {
        let gpu = self
            .viewport_gpu
            .as_ref()
            .ok_or("a transparent playblast needs the graphics card")?;
        let (rect, pixels_per_point) = job
            .alpha_draw
            .ok_or("the recorded 3D view is unavailable")?;
        let (size, rgba) = gpu.read_view(job.view)?;
        let image =
            egui::ColorImage::from_rgba_premultiplied([size[0] as usize, size[1] as usize], &rgba);
        Ok((std::sync::Arc::new(image), rect, rect.min, pixels_per_point))
    }
}

/// Premultiplied to straight alpha, as PNG files and ffmpeg expect.
pub(crate) fn unpremultiply(picture: &mut image::RgbaImage) {
    for p in picture.pixels_mut() {
        let a = p[3];
        for c in &mut p.0[..3] {
            *c = match a {
                0 => 0,
                255 => *c,
                a => ((u32::from((*c).min(a)) * 255 + u32::from(a) / 2) / u32::from(a)) as u8,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiplied_colours_are_divided_out() {
        let mut picture =
            image::RgbaImage::from_raw(3, 1, vec![0, 0, 0, 0, 200, 30, 10, 255, 100, 15, 5, 127])
                .unwrap();
        unpremultiply(&mut picture);
        assert_eq!(picture.get_pixel(0, 0).0, [0, 0, 0, 0], "clear stays clear");
        assert_eq!(
            picture.get_pixel(1, 0).0,
            [200, 30, 10, 255],
            "opaque as is"
        );
        let p = picture.get_pixel(2, 0).0;
        assert!(p[0].abs_diff(200) <= 2 && p[3] == 127, "{p:?}");
    }
}
