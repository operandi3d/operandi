//! A color gradient as a value: what a Color Gradient user channel and a
//! kit's `color_gradient` rows hold. The keys are the Gradient layer's
//! (`gradient.rs`), a linear RGB color with alpha each, at positions from
//! 0 to 1. What the positions stand for is up to whoever reads it.
//!
//! As data it is a list of keys, `[{"at": 0, "out": [r, g, b, a],
//! "shape": "Smooth"}, ...]`, the way a scene saves every gradient. The
//! alpha and the shape may be left out.
use super::gradient::{Curve, Key, KeyShape, MAX_KEYS};
use crate::Result;
use serde::Deserialize;
use serde_json::{Value, json};

/// RGB and alpha over a position.
pub type ColorGradient = Curve<[f64; 4]>;

/// Where the keys may be.
pub const SPAN: (f64, f64) = (0., 1.);

/// What a gradient holds until someone changes it: black to white.
pub fn new_gradient() -> ColorGradient {
    let key = |at, level| Key {
        at,
        out: [level, level, level, 1.],
        shape: KeyShape::Linear,
    };
    Curve {
        keys: vec![key(SPAN.0, 0.), key(SPAN.1, 1.)],
    }
}

/// A key as written: the color with or without its alpha.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenKey {
    at: f64,
    out: Vec<f64>,
    #[serde(default)]
    shape: KeyShape,
}

/// The gradient `value` means, its keys in order.
pub fn read(value: &Value) -> Result<ColorGradient> {
    let written: Vec<WrittenKey> = Vec::deserialize(value).map_err(|why| {
        format!(
            "a color gradient is a list of keys like {{\"at\": 0, \"out\": [1, 1, 1], \"shape\": \"Linear\"}} ({why})"
        )
    })?;
    let mut keys = Vec::with_capacity(written.len());
    for key in written {
        let out = match key.out[..] {
            [r, g, b] => [r, g, b, 1.],
            [r, g, b, a] => [r, g, b, a],
            _ => return Err("a color gradient key's out is red, green, blue and alpha".into()),
        };
        keys.push(Key {
            at: key.at,
            out,
            shape: key.shape,
        });
    }
    let mut gradient = Curve { keys };
    gradient.sort();
    check(&gradient)?;
    Ok(gradient)
}

/// [`read`] from text, as commands and renderer settings carry it.
pub fn parse(text: &str) -> Result<ColorGradient> {
    let value: Value =
        serde_json::from_str(text).map_err(|why| format!("a color gradient is JSON ({why})"))?;
    read(&value)
}

/// The gradient as data; [`read`] gives it back.
pub fn value(gradient: &ColorGradient) -> Value {
    json!(gradient)
}

/// The gradient as text; [`parse`] gives it back.
pub fn text(gradient: &ColorGradient) -> String {
    value(gradient).to_string()
}

fn check(gradient: &ColorGradient) -> Result<()> {
    if gradient.keys.is_empty() || gradient.keys.len() > MAX_KEYS {
        return Err(format!("a color gradient has 1 to {MAX_KEYS} keys"));
    }
    let fits = |key: &Key<[f64; 4]>| {
        let [color @ .., alpha] = key.out;
        (SPAN.0..=SPAN.1).contains(&key.at)
            && color.iter().all(|c| c.is_finite() && *c >= 0.)
            && (0. ..=1.).contains(&alpha)
    };
    if !gradient.keys.iter().all(fits) {
        return Err(
            "a color gradient's positions and alphas are 0 to 1 and its colors 0 or more".into(),
        );
    }
    Ok(())
}

/// Adds a key in the middle of the widest gap, with the color there now, so
/// the gradient looks the same until the key is changed.
pub fn add_key(gradient: &mut ColorGradient) {
    if gradient.keys.len() >= MAX_KEYS {
        return;
    }
    let mut stops = vec![SPAN.0];
    stops.extend(gradient.keys.iter().map(|k| k.at));
    stops.push(SPAN.1);
    let widest = stops
        .windows(2)
        .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])));
    let at = widest.map_or(SPAN.0, |gap| (gap[0] + gap[1]) / 2.);
    let before = gradient.keys.iter().rfind(|k| k.at <= at);
    let shape = before.or(gradient.keys.first()).map(|k| k.shape);
    gradient.keys.push(Key {
        at,
        out: gradient.sample(at),
        shape: shape.unwrap_or_default(),
    });
    gradient.sort();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gradient_reads_back_from_its_data_and_its_text() {
        let gradient = read(&json!([
            {"at": 1, "out": [4, 0.5, 0], "shape": "Stepped"},
            {"at": 0.25, "out": [0, 0, 1, 0.5]},
        ]))
        .unwrap();
        assert_eq!(gradient.keys[0].at, 0.25, "in order");
        assert_eq!(gradient.keys[0].shape, KeyShape::Smooth);
        assert_eq!(gradient.keys[1].out, [4., 0.5, 0., 1.]);
        assert_eq!(read(&value(&gradient)).unwrap(), gradient);
        assert_eq!(parse(&text(&gradient)).unwrap(), gradient);
        assert_eq!(parse(&text(&new_gradient())).unwrap(), new_gradient());
    }

    #[test]
    fn what_is_no_gradient_is_refused() {
        for bad in [
            json!("red"),
            json!([]),
            json!([[0, 1]]),
            json!([{"at": 0}]),
            json!([{"at": 0, "out": [1, 1]}]),
            json!([{"at": 1.5, "out": [1, 1, 1]}]),
            json!([{"at": -0.1, "out": [1, 1, 1]}]),
            json!([{"at": 0, "out": [-1, 1, 1]}]),
            json!([{"at": 0, "out": [1, 1, 1, 2]}]),
            json!([{"at": 0, "out": [1, 1, 1], "shape": "Wavy"}]),
            json!([{"at": 0, "out": [1, 1, 1], "colour": 1}]),
            json!(vec![json!({"at": 0, "out": [1, 1, 1]}); MAX_KEYS + 1]),
        ] {
            assert!(read(&bad).is_err(), "{bad}");
        }
        assert!(parse("[").is_err());
    }

    #[test]
    fn a_new_key_goes_in_the_widest_gap_and_changes_nothing() {
        let mut gradient = new_gradient();
        let before = gradient.table(0., 1., 11);
        add_key(&mut gradient);
        assert_eq!(gradient.keys[1].at, 0.5);
        add_key(&mut gradient);
        assert_eq!(gradient.keys.len(), 4);
        for (a, b) in before.iter().zip(gradient.table(0., 1., 11)) {
            assert!((a[0] - b[0]).abs() < 1e-9);
        }
        let mut one = Curve::single([1., 0., 0., 1.]);
        add_key(&mut one);
        assert_eq!(one.keys[1].at, 0.5);
        for _ in 0..MAX_KEYS {
            add_key(&mut one);
        }
        assert_eq!(one.keys.len(), MAX_KEYS);
        assert!(check(&one).is_ok());
    }
}
