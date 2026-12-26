//! Moving a colour in OKLCH, Björn Ottosson's perceptual space, as the tokens' recipes do, and
//! fitting a label's lightness to a contrast: `kubaos-tokens`' `oklch` module, on 8-bit channels,
//! so a role computed here from the live palette is the one the tokens compute from the fallback.
//!
//! <https://bottosson.github.io/posts/oklab/>

/// How many halvings the gamut fit searches by: far below an 8 bit channel's step.
const HALVINGS: u32 = 40;

fn linear(v: f64) -> f64 {
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn encoded(v: f64) -> f64 {
    if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// A colour in OKLCH: lightness 0 to 1, chroma from 0, hue in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl Oklch {
    /// The 8-bit sRGB colour `rgb` in OKLCH. A grey's hue is 0.
    pub fn of(rgb: [u8; 3]) -> Oklch {
        let [red, green, blue] = rgb.map(|c| linear(f64::from(c) / 255.0));
        let long = (0.412_221_470_8 * red + 0.536_332_536_3 * green + 0.051_445_992_9 * blue).cbrt();
        let medium = (0.211_903_498_2 * red + 0.680_699_545_1 * green + 0.107_396_956_6 * blue).cbrt();
        let short = (0.088_302_461_9 * red + 0.281_718_837_6 * green + 0.629_978_700_5 * blue).cbrt();
        let lightness = 0.210_454_255_3 * long + 0.793_617_785 * medium - 0.004_072_046_8 * short;
        let green_red = 1.977_998_495_1 * long - 2.428_592_205 * medium + 0.450_593_709_9 * short;
        let blue_yellow = 0.025_904_037_1 * long + 0.782_771_766_2 * medium - 0.808_675_766 * short;
        let chroma = green_red.hypot(blue_yellow);
        let hue = if chroma < 1e-6 {
            0.0
        } else {
            blue_yellow.atan2(green_red)
        };
        Oklch {
            l: lightness,
            c: chroma,
            h: hue,
        }
    }

    /// Its linear sRGB channels, unclamped: outside 0 to 1 where it is out of gamut.
    fn linear(self) -> [f64; 3] {
        let (sin, cos) = self.h.sin_cos();
        let (green_red, blue_yellow) = (self.c * cos, self.c * sin);
        let long = (self.l + 0.396_337_777_4 * green_red + 0.215_803_757_3 * blue_yellow).powi(3);
        let medium = (self.l - 0.105_561_345_8 * green_red - 0.063_854_172_8 * blue_yellow).powi(3);
        let short = (self.l - 0.089_484_177_5 * green_red - 1.291_485_548 * blue_yellow).powi(3);
        [
            4.076_741_662_1 * long - 3.307_711_591_3 * medium + 0.230_969_929_2 * short,
            -1.268_438_004_6 * long + 2.609_757_401_1 * medium - 0.341_319_396_5 * short,
            -0.004_196_086_3 * long - 0.703_418_614_7 * medium + 1.707_614_701 * short,
        ]
    }

    fn in_gamut(self) -> bool {
        self.linear().iter().all(|v| (-1e-9..=1.0 + 1e-9).contains(v))
    }

    /// The colour in 8-bit sRGB, its chroma lowered at the same hue and lightness until it fits,
    /// each channel rounded half up.
    pub fn to_rgb(self) -> [u8; 3] {
        let mut fitted = Oklch {
            l: self.l.clamp(0.0, 1.0),
            c: self.c.max(0.0),
            h: self.h,
        };
        if !fitted.in_gamut() {
            let (mut inside, mut outside) = (0.0, fitted.c);
            for _ in 0..HALVINGS {
                let middle = f64::midpoint(inside, outside);
                if (Oklch { c: middle, ..fitted }).in_gamut() {
                    inside = middle;
                } else {
                    outside = middle;
                }
            }
            fitted.c = inside;
        }
        fitted.linear().map(|v| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "Clamped to 0..=255 and rounded first."
            )]
            let byte = (encoded(v.clamp(0.0, 1.0)) * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8;
            byte
        })
    }
}

/// WCAG 2.1's contrast ratio of two 8-bit colours, as `kubaos-tokens`' `contrast::ratio` works it
/// out, in `f32` on channels 0 to 1, so a fit lands where the tokens' does.
fn ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    let luminance = |c: [u8; 3]| {
        let channel = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c[0]) + 0.7152 * channel(c[1]) + 0.0722 * channel(c[2])
    };
    let (la, lb) = (luminance(a), luminance(b));
    let (light, dark) = if la > lb { (la, lb) } else { (lb, la) };
    (light + 0.05) / (dark + 0.05)
}

/// `colour` with its OKLCH lightness moved, at the same hue and chroma, only as far as it takes to
/// hold `minimum` against every one of `backgrounds`: up when it starts lighter than them all,
/// down otherwise, and the other way when that way can't hold. `kubaos-tokens`' `fit_text`.
pub(crate) fn fit_text(colour: [u8; 3], backgrounds: &[[u8; 3]], minimum: f32) -> [u8; 3] {
    let holds = |c: [u8; 3]| backgrounds.iter().all(|&bg| ratio(c, bg) >= minimum);
    if holds(colour) {
        return colour;
    }
    let start = Oklch::of(colour);
    let lighter = backgrounds.iter().all(|&bg| Oklch::of(bg).l <= start.l);
    let at = |l: f64| Oklch { l, ..start }.to_rgb();
    let first = if lighter { 1.0 } else { 0.0 };
    let Some(end) = [first, 1.0 - first].into_iter().find(|&end| holds(at(end))) else {
        return at(first);
    };
    let (mut failing, mut holding) = (start.l, end);
    for _ in 0..HALVINGS {
        let middle = f64::midpoint(failing, holding);
        if holds(at(middle)) {
            holding = middle;
        } else {
            failing = middle;
        }
    }
    at(holding)
}
