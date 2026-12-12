//! A Render Output's Properties rows (render outputs v1 §2), split out of
//! `properties.rs` (split when touched): each change is one undo step (a
//! drag one step).
use super::*;
use operandi_core::render_outputs::OutputSettings;

impl Operandi {
    /// A Render Output's settings, top to bottom.
    pub(super) fn output_properties(&mut self, ui: &mut Ui, id: NodeId) {
        let before = self.editor.scene.shader_tree.output_settings(id);
        let mut s = before.clone();
        ui.add_space(4.);
        ui.strong("Output");
        if self.output_denoise_row(ui, id, &mut s) {
            return;
        }
        let mut continuing = output_head_rows(ui, &mut s);
        let effect = self.output_effect(id);
        let crypto = effect == Some(OutputEffect::Cryptomatte);
        let heat_map = effect == Some(OutputEffect::ShadedAaSamples);
        // Group D: the expression, its presets and its status line.
        self.lpe_rows(ui, effect, &mut s);
        continuing |= output_data_rows(ui, crypto, heat_map, &mut s);
        continuing |= output_channel_rows(ui, heat_map, &mut s);
        self.commit_output(id, &before, s, continuing);
    }

    /// The output's Effect, if `id` is a Render Output.
    fn output_effect(&self, id: NodeId) -> Option<OutputEffect> {
        self.editor
            .scene
            .shader_tree
            .get(id)
            .and_then(|n| match n.kind {
                NodeKind::RenderOutput(e) => Some(e),
                _ => None,
            })
    }

    /// Denoising. Returns true when it changed the render settings (the
    /// panel then stops for this frame).
    fn output_denoise_row(&mut self, ui: &mut Ui, id: NodeId, s: &mut OutputSettings) -> bool {
        use operandi_core::render_outputs::Denoiser;
        if self.output_effect(id) != Some(OutputEffect::FinalColor) {
            crate::option_row::field_row(ui, "Denoising", |ui| {
                enum_combo(ui, "output-denoiser", Denoiser::ALL, &mut s.denoiser, |d| {
                    d.label()
                });
            });
            return false;
        }
        // RI-Q05 (provisional RI-B03): Final Color's Denoising is the
        // render's one denoise switch, Open Image Denoise or none.
        let on = self.editor.scene.render.denoise;
        let mut d = if on { Denoiser::Oidn } else { Denoiser::None };
        crate::option_row::field_row(ui, "Denoising", |ui| {
            enum_combo(
                ui,
                "output-denoiser",
                &[Denoiser::None, Denoiser::Oidn],
                &mut d,
                |d| d.label(),
            );
        })
        .response
        .on_hover_text("Clean up the finished render's noise (every Final Color output)");
        if (d != Denoiser::None) == on {
            return false;
        }
        let mut r = self.editor.scene.render.clone();
        r.denoise = !on;
        self.run(Command::SetRenderSettings(r));
        true
    }

    /// Records the edit: `item.channel layer:<id>` for a one-setting
    /// change (UIC-164/165), core's SetOutput otherwise.
    fn commit_output(
        &mut self,
        id: NodeId,
        before: &OutputSettings,
        s: OutputSettings,
        continuing: bool,
    ) {
        if s == *before {
            return;
        }
        // Core's SetOutput is used only when it is exactly this change.
        if let Some(line) = output_edit_line(id, &before.channel_json(), &s.channel_json())
            && let Some(Ok(Some(Command::ShaderTree(ShaderTreeEdit::SetOutput {
                settings: built,
                ..
            })))) = operandi_core::command_line::command_for_line(&mut self.editor, &line)
            && *built == s
        {
            #[cfg(test)]
            crate::ui_inventory::note_command(&line);
            self.run(Command::ShaderTree(ShaderTreeEdit::SetOutput {
                node: id,
                settings: built,
                continuing,
            }));
            return;
        }
        self.run(Command::ShaderTree(ShaderTreeEdit::SetOutput {
            node: id,
            settings: Box::new(s),
            continuing,
        }));
    }
}

/// Exposure Control through Format. Returns whether a drag continues.
fn output_head_rows(ui: &mut Ui, s: &mut OutputSettings) -> bool {
    use operandi_core::render_outputs::{Contours, ExposureControl, ToneMap};
    let mut continuing = false;
    crate::option_row::field_row(ui, "Exposure Control", |ui| {
        enum_combo(
            ui,
            "output-exposure",
            ExposureControl::ALL,
            &mut s.exposure,
            |e| e.label(),
        );
    });
    crate::option_row::field_row(ui, "Tone Map Type", |ui| {
        enum_combo(ui, "output-tone-map", ToneMap::ALL, &mut s.tone_map, |t| {
            t.label()
        });
    });
    crate::option_row::field_row(ui, "Contours", |ui| {
        enum_combo(ui, "output-contours", Contours::ALL, &mut s.contours, |c| {
            c.label()
        });
    });
    crate::option_row::field_row(ui, "Occlusion Rays", |ui| {
        let r = ui.add(crate::numeric_tab::DragValue::new(&mut s.occlusion_rays).range(1..=4096));
        continuing |= r.dragged() && !r.drag_started();
    });
    output_file_rows(ui, s);
    continuing
}

/// RO-Q04 v2: where a saved render puts this output, and how.
fn output_file_rows(ui: &mut Ui, s: &mut OutputSettings) {
    crate::option_row::field_row(ui, "Output Filename", |ui| {
        let response = ui
            .add(
                egui::TextEdit::singleline(&mut s.filename)
                    .hint_text("Render N (output name)")
                    .desired_width(160.),
            )
            .on_hover_text(
                "Saved with the render, relative to its folder; empty uses the render's name",
            );
        crate::numeric_tab::register(ui, &response, Some(s.filename.as_str()));
    });
    crate::option_row::field_row(ui, "Format", |ui| {
        let shown = if s.format.is_empty() {
            "(as the render)".to_owned()
        } else {
            s.format.clone()
        };
        ComboBox::from_id_salt("output-format")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.format, String::new(), "(as the render)");
                // OpenEXR Multilayer is the whole render, saved from
                // the render window (RO-Q17).
                for f in crate::image_viewer::SaveFormat::per_output() {
                    ui.selectable_value(&mut s.format, f.label().to_owned(), f.label());
                }
            });
    });
}

/// Group C: the numbers this output writes. Colorspace is greyed for
/// Cryptomatte, whose ids are always linear, and the heat map (UIC-117,
/// reason in the tooltip); Cryptomatte's own rows are greyed for the other
/// types. Returns whether a drag continues.
fn output_data_rows(ui: &mut Ui, crypto: bool, heat_map: bool, s: &mut OutputSettings) -> bool {
    use crate::unavailable::unless;
    use operandi_core::render_outputs::OutputColorspace;
    ui.gated_ui(
        unless(
            !crypto && !heat_map,
            if heat_map {
                "The heat map's colours are written as they are (a data output)"
            } else {
                "Cryptomatte's ids and coverage are always linear numbers"
            },
        ),
        |ui| {
            crate::option_row::field_row(ui, "Colorspace", |ui| {
                enum_combo(
                    ui,
                    "output-colorspace",
                    OutputColorspace::ALL,
                    &mut s.colorspace,
                    |c| c.label(),
                );
            })
            .response
            .on_hover_text(
                "Default: beauty outputs are sRGB in 8/16-bit files and linear in \
                 float files; data outputs are always linear. Linear or sRGB forces \
                 the numbers written and how the render window shows them.",
            );
        },
    );
    cryptomatte_rows(ui, crypto, s)
}

/// Cryptomatte Type and Levels, greyed for the other types (UIC-117).
/// Returns whether a drag continues.
fn cryptomatte_rows(ui: &mut Ui, crypto: bool, s: &mut OutputSettings) -> bool {
    use operandi_core::render_outputs::CryptomatteType;
    let mut continuing = false;
    let why = crate::unavailable::unless(crypto, "Set the Effect to Cryptomatte first");
    ui.gated_ui(why, |ui| {
        crate::option_row::field_row(ui, "Cryptomatte Type", |ui| {
            enum_combo(
                ui,
                "output-cryptomatte-type",
                CryptomatteType::ALL,
                &mut s.cryptomatte_type,
                |t| t.label(),
            );
        })
        .response
        .on_hover_text("Which ids the matte ranks: objects, materials or assets");
    });
    ui.gated_ui(why, |ui| {
        crate::option_row::field_row(ui, "Cryptomatte Levels", |ui| {
            let r = ui.add(
                crate::numeric_tab::DragValue::new(&mut s.cryptomatte_levels)
                    .range(2..=16)
                    .speed(0.1),
            );
            continuing |= r.dragged() && !r.drag_started();
        })
        .response
        .on_hover_text("Ids ranked per pixel: 2 to 16, even numbers");
    });
    // Cycles ranks two levels per pass: keep it even.
    s.cryptomatte_levels = (s.cryptomatte_levels.div_ceil(2) * 2).clamp(2, 16);
    continuing
}

/// The plain channel rows, in `OutputSettings::channels` order. Returns
/// whether a drag continues.
fn output_channel_rows(ui: &mut Ui, heat_map: bool, s: &mut OutputSettings) -> bool {
    let mut continuing = false;
    for (name, channel) in s.channels() {
        if heat_map && name == "Image Processing" {
            // RO-Q29: the heat map is never processed; shown off and
            // greyed with the reason (UIC-117).
            let why = crate::unavailable::unless(
                false,
                "Shaded AA Samples is a diagnostic picture: it is never processed",
            );
            ui.gated_ui(why, |ui| {
                crate::option_row::check(ui, name, &mut false);
            });
        } else if let Channel::Bool(b) = channel {
            crate::option_row::check(ui, name, b);
        } else {
            crate::option_row::field_row(ui, name, |ui| {
                continuing |= channel_widget(ui, channel);
            });
        }
    }
    continuing
}
