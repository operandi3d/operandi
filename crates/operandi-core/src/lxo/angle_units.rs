//! LXO import: degrees and radians. The file keeps an angle in radians, as
//! Operandi does, but its links carry the number of degrees (measured,
//! LXO-AR-Q03 and PL-C4, handoff 1.7): a plain number of 90 linked into a rotation turns the item
//! 90 degrees, and a rotation of 90 degrees gives a Math or an Expression
//! 90. An angle linked straight into an angle passes unchanged.
//!
//! Operandi's links and modifiers pass numbers as they are stored, so what
//! crosses between the two has to be converted in a formula.
use super::rig_import::replace_words;
use crate::Scene;
use crate::animation::ChannelKey;
use crate::rig::UserType;

/// An item's own rotation, its pivot's and the pivot's compensation.
const ROTATIONS: [&str; 3] = ["rot.", "pivot.rot.", "pivot.rotComp."];

/// A light's angles.
const LIGHT_ANGLES: [&str; 3] = ["coneAngle", "softEdge", "spread"];

/// Whether `key` holds an angle: a rotation, a light's angle, or a user
/// channel of that type.
pub(super) fn is_angle(scene: &Scene, key: &ChannelKey) -> bool {
    if ROTATIONS.iter().any(|r| key.channel.starts_with(r)) {
        return true;
    }
    if let Some(user) = scene.animation.rig.user_channel(key.item, &key.channel) {
        return user.ty == UserType::Angle;
    }
    let light = scene.item(key.item).is_some_and(|i| i.light.is_some());
    light && LIGHT_ANGLES.contains(&key.channel.as_str())
}

/// The modifier inputs in `wired` that read an angle.
pub(super) fn inputs<'a>(scene: &Scene, wired: &[(&'a str, ChannelKey)]) -> Vec<&'a str> {
    let angles = wired.iter().filter(|(_, key)| is_angle(scene, key));
    angles.map(|(name, _)| *name).collect()
}

/// `formula` reading the inputs `turned` in degrees.
pub(super) fn in_degrees(formula: &str, turned: &[&str]) -> String {
    let degrees = |word: &str| format!("({word} * 180 / pi)");
    replace_words(formula, |word| {
        turned.contains(&word).then(|| degrees(word))
    })
}

/// `formula`, a number of degrees, for a channel that holds radians.
pub(super) fn to_radians(formula: &str) -> String {
    format!("({}) * pi / 180", formula.trim())
}
