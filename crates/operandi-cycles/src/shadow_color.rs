//! A light's Shadow Color in Cycles (SHC-01..11). Cycles has no such
//! setting, so a light with one is sent as copies that add up to
//!
//!   light × what gets through + Shadow Color × what the shadow takes away
//!
//! on every surface: the light less the Shadow Color, casting shadows, plus
//! the Shadow Color casting none. Where nothing blocks the light that is the
//! light itself (SHC-03). Nothing is capped (SHC-04), so the first copy is
//! negative where the Shadow Color is the brighter one; Cycles takes that.
//!
//! Left as they were, because nobody has measured them: light in smoke,
//! beams and cloudy glass (SHC-14 says the rule doesn't hold there), lights
//! with image layers, mesh lights, and cylinder and dome lights, which Cycles
//! gets as glowing meshes and as part of the world
//! (docs/questions/light-shadow-color.md).
use super::*;

/// What a light reaches. The numbers are `OC_LIGHT_REACHES_*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum LightReach {
    #[default]
    All = 0,
    /// Surfaces, not volumes.
    Surfaces = 1,
    /// Volumes, and the camera when the light is visible to it.
    Rest = 2,
}

/// `light` as the lights that give its shadows `color` (at the light's own
/// power), or just itself when nothing would change.
pub(crate) fn split(light: SceneLight, color: [f32; 3]) -> Vec<SceneLight> {
    let shadowless = !light.cast_shadow || light.shadow_membership == Some(0);
    if color == [0.0; 3] || shadowless || !light.layers.is_empty() {
        return vec![light];
    }
    // No shape of its own: nothing sees it but the surfaces it lights.
    let surfaces = |strength: [f32; 3], cast_shadow: bool| SceneLight {
        strength,
        cast_shadow,
        visible_to_camera: false,
        visible_to_reflection: false,
        visible_to_refraction: false,
        reach: LightReach::Surfaces,
        ..light.clone()
    };
    let fill = surfaces(color, false);
    if light.visible_to_reflection || light.visible_to_refraction {
        // Mirrors must see the light at its own brightness, so it stays
        // whole. Noisier: the other two cancel out only on average.
        let shadow = surfaces(color.map(|c| -c), true);
        return vec![light, shadow, fill];
    }
    let less: [f32; 3] = std::array::from_fn(|i| light.strength[i] - color[i]);
    let lit = surfaces(less, true);
    let rest = SceneLight {
        reach: LightReach::Rest,
        ..light
    };
    vec![lit, fill, rest]
}

/// Whether Cycles tints the shadows of this kind of light.
pub fn has_shadow_color(kind: LightKind) -> bool {
    matches!(
        kind,
        LightKind::Directional
            | LightKind::Point
            | LightKind::Spot
            | LightKind::Area
            | LightKind::Photometric
    )
}

/// The status line for a Shadow Color that Cycles can't show.
pub(crate) fn note(lights: &[&LightSettings]) -> Option<String> {
    let left_out = lights.iter().any(|l| {
        let has_image = l.layers.iter().any(|i| i.enabled && !i.image.is_empty());
        l.stored.shadow_color != [0.0; 3]
            && l.shadow != ShadowType::None
            && (!has_shadow_color(l.kind) || has_image)
    });
    left_out.then(|| {
        "Shadow Color isn't used by Cylinder, Dome and Mesh Lights, or lights with an image"
            .to_string()
    })
}
