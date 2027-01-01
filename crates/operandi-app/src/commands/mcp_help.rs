//! The MCP Bridge's `help_point` and `lesson`: an AI shows the person where a
//! command is, plays them a lesson and reads how far they got. Pointing is
//! Show Me Where (`window_layout/show_where.rs`); a lesson handed over is
//! checked in `window_layout/tips_window/lesson_outside.rs`.
use super::mcp::check_keys;
use crate::*;
use serde_json::Value;
use std::time::{Duration, Instant};

/// The tabs are opened one a frame, so the answer takes a few.
pub(super) const POINT_TIMEOUT: Duration = Duration::from_secs(10);

type Answer = std::result::Result<Value, String>;

fn text<'a>(args: &'a Value, key: &str) -> Option<&'a str> {
    let text = args.get(key).and_then(Value::as_str).map(str::trim);
    text.filter(|t| !t.is_empty())
}

impl Operandi {
    /// Starts pointing; `mcp_point_answer` says where.
    pub(super) fn mcp_help_point(&mut self, args: &Value) -> std::result::Result<Instant, String> {
        check_keys("help_point", args, &["command"])?;
        let command = text(args, "command").ok_or("help_point needs a command, e.g. \"Bevel\"")?;
        if command != crate::window_layout::show_where::VIEW && !self.names_command(command) {
            return Err(format!(
                "\"{command}\" isn't a command; command_help lists them, and \"3D View\" is the view"
            ));
        }
        self.show_where_for_long(command);
        Ok(Instant::now() + POINT_TIMEOUT)
    }

    pub(super) fn mcp_point_answer(&self, deadline: Instant) -> Option<Answer> {
        if let Some(found) = self.found_where() {
            return Some(Ok(found));
        }
        if !self.show_where_on() {
            return Some(Err(
                "The person clicked or typed before the button was found".into(),
            ));
        }
        (Instant::now() >= deadline).then(|| {
            Err("Operandi's window isn't drawing (hidden or minimized), so nothing shows".into())
        })
    }

    pub(super) fn mcp_lesson(&mut self, args: &Value) -> Answer {
        check_keys("lesson", args, &["action", "about", "lesson"])?;
        let (about, lesson) = (text(args, "about"), args.get("lesson"));
        let action = text(args, "action").ok_or("lesson needs an action: play, status or stop")?;
        if action != "play" && (about.is_some() || lesson.is_some()) {
            return Err("about and lesson go with action play".into());
        }
        match (action, about, lesson) {
            ("play", Some(about), None) => self.play_lesson_about(about)?,
            ("play", None, Some(lesson)) => self.play_lesson_from_ai(lesson)?,
            ("play", ..) => return Err("play needs about or lesson, one of them".into()),
            ("stop", ..) => self.stop_lesson_from_ai()?,
            ("status", ..) => {}
            _ => return Err(format!("lesson has no action {action}")),
        }
        Ok(self.lesson_progress())
    }

    /// Reading how far a lesson got changes nothing, so it always answers.
    pub(super) fn mcp_only_reads(tool: &str, args: &Value) -> bool {
        tool == "lesson" && text(args, "action") == Some("status")
    }
}
