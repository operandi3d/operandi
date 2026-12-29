//! Opening a model file (OBJ, USD, LXO, a kit's type...) from a script, a
//! macro or the MCP bridge (#2857). Nobody is there to choose options, watch
//! a progress window or close a result, so the import takes its options from
//! the preferences and defaults, the line returns when the file is open, and
//! notes and errors go in the status line and the line's answer.
use crate::*;
use std::time::Duration;

/// How long to wait before looking again whether the reader is done.
const POLL_EVERY: Duration = Duration::from_millis(5);

impl Operandi {
    /// Tells why an import failed; the status line already says it. A person
    /// gets it in the Import Result dialog too.
    pub(crate) fn report_import_error(&mut self) {
        if self.a_person_runs_this() {
            self.import_message = Some(self.status.clone());
        } else {
            self.last_failure = Some(self.status.clone());
        }
    }

    /// Tells what an import that worked has to say: `message` in the Import
    /// Result dialog, or in the status line when no person runs the line.
    pub(crate) fn report_import_notes(&mut self, message: String) {
        if !self.told_in_status(&message) {
            self.import_message = Some(message);
        }
    }

    /// Waits for an import that reads on a worker thread when no person runs
    /// the line: the lines after it work on the opened file. An LXO that
    /// can't come in whole comes in with its complete groups, as with
    /// `scene.importReference`; the notes name what was left out.
    pub(crate) fn finish_unattended_import(&mut self) {
        if self.a_person_runs_this() {
            return;
        }
        while self.import_job.is_some() || self.kit_import_job.is_some() {
            self.poll_import();
            self.poll_kit_import();
            std::thread::sleep(POLL_EVERY);
        }
        if let Some(ready) = self.import_ready.take() {
            self.commit_import(ready);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::box_app;
    use operandi_core::Source;

    /// The sources with nobody there to answer a dialog.
    const UNATTENDED: [Source; 3] = [Source::Script, Source::Macro, Source::Bridge];
    const QUAD_OBJ: &str = "o Card\nv 0 0 0\nv 1 0 0\nv 1 1 0\nv 0 1 0\nf 1 2 3 4\n";
    const TRIANGLE_USD: &str = "#usda 1.0\n(\n metersPerUnit = 1\n upAxis = \"Y\"\n)\ndef Mesh \"Card\"\n{\n int[] faceVertexCounts = [3]\n int[] faceVertexIndices = [0, 1, 2]\n point3f[] points = [(0, 0, 0), (1, 0, 0), (0, 1, 0)]\n}\n";

    /// A folder of its own for test `name`.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("operandi-2857-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn lxo() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../operandi-core/tests/fixtures/lxo-legacy/LG-01-v40-appv9-tail70.lxo")
    }

    fn polygons(a: &Operandi) -> usize {
        let items = &a.editor.scene.items;
        items.iter().map(|i| i.mesh.faces.len()).sum()
    }

    /// The line returns with the file open: no options, progress or result
    /// dialog, and the next line works on the new scene.
    #[test]
    fn a_script_opens_model_files_without_a_dialog() {
        let dir = folder("open");
        let (obj, usd) = (dir.join("card.obj"), dir.join("card.usda"));
        std::fs::write(&obj, QUAD_OBJ).unwrap();
        std::fs::write(&usd, TRIANGLE_USD).unwrap();
        for source in UNATTENDED {
            for (file, count) in [
                (obj.clone(), Some(1)),
                (usd.clone(), Some(1)),
                (lxo(), None),
            ] {
                let mut a = box_app();
                let line = format!("scene.open {}", file.display());
                assert_eq!(a.execute_reporting(source, &line), Ok(()), "{line}");
                assert_eq!(a.open_dialog(), None, "{source:?} {line}");
                assert!(a.path.is_none(), "an unsaved scene");
                assert!(a.status.contains("mported"), "{}", a.status);
                match count {
                    Some(n) => assert_eq!(polygons(&a), n, "{line}"),
                    None => assert!(polygons(&a) > 0, "{line}"),
                }
                let before = a.editor.scene.items.len();
                assert_eq!(a.execute_reporting(source, "item.create mesh"), Ok(()));
                assert_eq!(a.editor.scene.items.len(), before + 1);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// OI-12: a script's OBJ follows the preferences, not the dialog.
    #[test]
    fn a_scripts_obj_follows_the_preferences() {
        use operandi_core::interchange::{self, FileUnit, IoOptions};
        let dir = folder("prefs");
        let obj = dir.join("card.obj");
        std::fs::write(&obj, QUAD_OBJ).unwrap();
        let before = interchange::io_options();
        interchange::set_io_options(IoOptions {
            obj_import_units: FileUnit::ALL[1],
            ..before
        });
        let mut a = box_app();
        let line = format!("scene.open {}", obj.display());
        let result = a.execute_reporting(Source::Script, &line);
        interchange::set_io_options(before);
        assert_eq!(result, Ok(()));
        let mesh = a.editor.scene.items.iter().find(|i| i.is_mesh()).unwrap();
        let widest = mesh.mesh.points().iter().map(|p| p.x).fold(0.0, f64::max);
        assert!((widest - 0.01).abs() < 1e-9, "centimeters: {widest}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Whatever can't be read is the line's error, from `scene.open` and
    /// from the import commands, and the scene stays.
    #[test]
    fn a_damaged_model_file_is_the_lines_error() {
        let dir = folder("damaged");
        let bad = |name: &str| {
            let path = dir.join(name);
            std::fs::write(&path, "f 1 2 9\n").unwrap();
            path.display().to_string()
        };
        let (obj, usd, lxo) = (bad("bad.obj"), bad("bad.usda"), bad("bad.lxo"));
        for line in [
            format!("scene.open {obj}"),
            format!("scene.open {usd}"),
            format!("scene.open {lxo}"),
            format!("operandi.obj.import filename:{obj}"),
            format!("operandi.usd.import filename:{usd}"),
            format!("operandi.obj.import filename:{obj} units:furlongs"),
            format!("operandi.usd.import filename:{usd} units:furlongs"),
            format!("scene.importReference filename:{obj}"),
        ] {
            let mut a = box_app();
            let scene = a.editor.scene.clone();
            let result = a.execute_reporting(Source::Script, &line);
            assert!(result.is_err(), "{line}: {}", a.status);
            assert_eq!(a.open_dialog(), None, "{line}");
            assert!(a.editor.scene == scene, "{line}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file big enough for the progress window is open when the line
    /// returns.
    #[test]
    fn a_script_waits_for_a_big_file() {
        let dir = folder("big");
        let obj = dir.join("big.obj");
        let size = crate::files::background_import::BACKGROUND_BYTES as usize;
        // Comment lines make it big and quick to read.
        let filler = format!("#{}\n", "-".repeat(1022));
        let text = format!("{QUAD_OBJ}{}", filler.repeat(size / filler.len() + 1));
        std::fs::write(&obj, text).unwrap();
        let mut a = box_app();
        let line = format!("scene.open {}", obj.display());
        assert_eq!(a.execute_reporting(Source::Script, &line), Ok(()));
        assert_eq!((a.open_dialog(), polygons(&a)), (None, 1), "{}", a.status);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A kit's file type comes in whole, without its options or the panel
    /// that picks parts.
    #[cfg(unix)]
    #[test]
    fn a_script_opens_a_kits_file_type_without_a_dialog() {
        use operandi_core::kit_import::{KitImporter, replace_kit_importers};
        use std::os::unix::fs::PermissionsExt;
        let dir = folder("kit");
        let (file, helper) = (dir.join("part.unattended2857"), dir.join("helper"));
        std::fs::write(&file, "ply\nformat ascii 1.0\nelement vertex 3\nproperty float x\nproperty float y\nproperty float z\nelement face 1\nproperty list uchar int vertex_indices\nend_header\n0 0 0\n1 0 0\n0 1 0\n3 0 1 2\n").unwrap();
        // Fails for anything but the import itself.
        std::fs::write(&helper, "#!/bin/sh\n[ $1 = import ] && cp \"$2\" \"$3\"\n").unwrap();
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
        let importer = KitImporter {
            kit_dir: dir.clone(),
            kit_id: "unattended".into(),
            kit_name: "Unattended".into(),
            label: "Unattended parts".into(),
            extensions: vec!["unattended2857".into()],
            output: "ply".into(),
            helper,
            timeout: Duration::from_secs(20),
            structure: true,
            structure_option: None,
            options: Vec::new(),
        };
        replace_kit_importers(&dir, vec![importer]);
        let mut a = box_app();
        let line = format!("scene.open {}", file.display());
        let result = a.execute_reporting(Source::Script, &line);
        replace_kit_importers(&dir, Vec::new());
        assert_eq!(result, Ok(()));
        assert_eq!((a.open_dialog(), polygons(&a)), (None, 1), "{}", a.status);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_person_still_gets_the_import_options() {
        let dir = folder("person");
        let (obj, usd) = (dir.join("card.obj"), dir.join("card.usda"));
        std::fs::write(&obj, QUAD_OBJ).unwrap();
        std::fs::write(&usd, TRIANGLE_USD).unwrap();
        for file in [obj, usd] {
            let mut a = box_app();
            let line = format!("scene.open {}", file.display());
            let _ = a.execute_reporting(Source::Typed, &line);
            assert!(a.obj_import.is_some() || a.usd_import.is_some(), "{line}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
