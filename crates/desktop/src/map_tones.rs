//! Colours for players who cannot tell red from green: ratings run from orange over sand
//! to blue. Only modes that rate countries change; flags and alliances keep their hues.
use super::{Comfort, Layer};
use crate::grand::lens::Lens;

pub(super) fn rated(layer: Layer) -> bool {
    match layer {
        Layer::Countries | Layer::Terrain | Layer::Spheres => false,
        Layer::Lens(lens) => !matches!(
            lens,
            Lens::Regime | Lens::Orgs | Lens::Alliances | Lens::Unions | Lens::Routes
        ),
        _ => true,
    }
}
/// The colour to draw, in a mode and under the player's comfort choice.
pub(super) fn tone(comfort: Comfort, layer: Layer, color: [f32; 3]) -> [f32; 3] {
    if comfort.distinct && rated(layer) {
        distinct(color)
    } else {
        color
    }
}
fn distinct(c: [f32; 3]) -> [f32; 3] {
    let high = c[0].max(c[1]).max(c[2]);
    let low = c[0].min(c[1]).min(c[2]);
    let chroma = high - low;
    if chroma < 0.06 {
        return c;
    }
    let hue = 60.0
        * if high == c[0] {
            ((c[1] - c[2]) / chroma).rem_euclid(6.0)
        } else if high == c[1] {
            (c[2] - c[0]) / chroma + 2.0
        } else {
            (c[0] - c[1]) / chroma + 4.0
        };
    // Hue, strength and lightness move together, so greys of the result differ as well.
    let (hue, chroma, high) = match hue {
        h if !(28.0..345.0).contains(&h) => (22.0, chroma, high),
        h if h < 70.0 => (44.0, chroma * 0.72, (high * 1.06).min(0.94)),
        h if h < 165.0 => (212.0, chroma.max(0.34), high * 0.96),
        h => (h, chroma, high),
    };
    let ramp = |n: f32| {
        let k = (n + hue / 60.0).rem_euclid(6.0);
        high - chroma * k.min(4.0 - k).clamp(0.0, 1.0)
    };
    [ramp(5.0), ramp(3.0), ramp(1.0)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::canvas::statistic_color;

    /// How a viewer without green cones sees a colour (Viénot 1999, on linear light).
    fn deuteranope(c: [f32; 3]) -> [f32; 3] {
        let [r, g, b] = c.map(|v| v.powf(2.2));
        [
            0.29275 * r + 0.70725 * g,
            0.29275 * r + 0.70725 * g,
            -0.02234 * r + 0.02234 * g + b,
        ]
        .map(|v| v.max(0.0).powf(1.0 / 2.2))
    }
    fn gap(a: [f32; 3], b: [f32; 3]) -> f32 {
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
    }
    #[test]
    fn ratings_stay_apart_without_red_and_green() {
        let on = Comfort {
            distinct: true,
            ..Default::default()
        };
        let layer = Layer::Approval;
        let shade = |v| tone(on, layer, statistic_color(layer, Some(v)));
        let seen = |v| deuteranope(shade(v));
        for (a, b) in [(30, 60), (60, 90), (30, 90)] {
            assert!(gap(seen(a), seen(b)) > 0.14, "{a} and {b}");
        }
        assert!(shade(90)[2] > shade(90)[0], "good is blue");
        assert!(shade(30)[0] > shade(30)[2], "bad is orange");
    }
    #[test]
    fn flags_and_the_default_palette_stay_untouched() {
        let green = [0.33, 0.60, 0.33];
        let on = Comfort {
            distinct: true,
            ..Default::default()
        };
        assert_eq!(tone(on, Layer::Countries, green), green);
        assert_eq!(tone(on, Layer::Lens(Lens::Orgs), green), green);
        assert_eq!(tone(Comfort::default(), Layer::Relations, green), green);
        assert_ne!(tone(on, Layer::Relations, green), green);
    }
}
