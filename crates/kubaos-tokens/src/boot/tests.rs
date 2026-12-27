use std::collections::BTreeSet;
use std::path::Path;

use super::GrubTheme;
use super::grub_value;
use super::plymouth_value;
use super::push_offset;
use super::references;

const TOKENS: &str = include_str!("../../../../design/tokens.toml");

fn tokens() -> crate::Tokens {
    crate::parse(TOKENS).expect("the repo's tokens hold every rule")
}

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

#[test]
fn a_script_names_tokens_wherever_it_reads_them_and_nowhere_else() {
    let mut names = BTreeSet::new();

    references("x = tokens.space.s8 * s + tokens.color.primary.r;", &mut names);
    references("my_tokens.size.row = 1; global.tokens.size.chip = 2;", &mut names);
    references("f(tokens.neon.strike[i], tokens.neon.strike.count)", &mut names);

    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    assert_eq!(
        names,
        ["color.primary.r", "neon.strike", "neon.strike.count", "space.s8"]
    );
}

#[test]
fn a_colour_is_set_as_its_three_channels_from_the_dark_palette() {
    let lines = plymouth_value(&tokens(), "color.surface_container_lowest.r").expect("a colour role");

    assert_eq!(
        lines,
        [
            "tokens.color.surface_container_lowest.r = 0.0745;",
            "tokens.color.surface_container_lowest.g = 0.0510;",
            "tokens.color.surface_container_lowest.b = 0.0314;",
        ]
    );
}

#[test]
fn a_length_a_curve_and_the_strike_are_set_as_the_tokens_hold_them() {
    let tokens = tokens();

    let field = plymouth_value(&tokens, "size.control_md").expect("a size");
    let curve = plymouth_value(&tokens, "easing.standard").expect("a curve");
    let steps = plymouth_value(&tokens, "neon.strike.count").expect("the strike's length");

    assert_eq!(field, ["tokens.size.control_md = 40;"]);
    assert_eq!(curve[0], "tokens.easing.standard[0] = 0.2;");
    assert_eq!(curve.len(), 4);
    assert_eq!(steps, ["tokens.neon.strike.count = 10;"]);
}

#[test]
fn a_script_reading_a_token_that_doesnt_exist_fails_to_generate() {
    let err = plymouth_value(&tokens(), "space.s6").expect_err("6 isn't a spacing step");

    assert!(err.to_string().contains("tokens.space.s6"), "{err}");
}

#[test]
fn grubs_template_takes_colours_fonts_and_sums_at_each_themes_scale() {
    let tokens = tokens();
    let value = |theme: &GrubTheme, expr: &str| grub_value(&tokens, root(), theme, expr).expect(expr);

    assert_eq!(value(&GrubTheme::ONE, "color.on_surface_variant"), "#d7c3b2");
    assert_eq!(value(&GrubTheme::TWO, "color.on_surface_variant"), "#d7c3b2");
    assert_eq!(value(&GrubTheme::ONE, "font.body_strong"), "Geist Medium Regular 14");
    assert_eq!(value(&GrubTheme::TWO, "font.body_strong"), "Geist Medium Regular 28");
    assert_eq!(value(&GrubTheme::TWO, "font.mono"), "Geist Mono Regular 24");
    assert_eq!(
        value(&GrubTheme::ONE, "size.row + space.s4 - type.body_strong.line"),
        "28"
    );
    assert_eq!(
        value(&GrubTheme::TWO, "size.row + space.s4 - type.body_strong.line"),
        "56"
    );
    assert_eq!(value(&GrubTheme::ONE, "size.dialog/2"), "250");
    assert_eq!(value(&GrubTheme::TWO, "size.dialog/2"), "500");
    assert_eq!(value(&GrubTheme::ONE, "suffix"), "");
    assert_eq!(value(&GrubTheme::TWO, "suffix"), "@2x");
}

#[test]
fn a_negative_offset_takes_the_sign_before_it_over() {
    let offset = |before: &str, value: &str| {
        let mut out = before.to_owned();
        push_offset(&mut out, value);
        out
    };

    assert_eq!(offset("top = 50%+", "-16"), "top = 50%-16");
    assert_eq!(offset("top = 50%-", "-16"), "top = 50%+16");
    assert_eq!(offset("top = 50%+", "16"), "top = 50%+16");
    assert_eq!(offset("width = ", "-16"), "width = -16");
}

#[test]
fn grubs_template_refuses_a_name_the_tokens_lack() {
    let err = grub_value(&tokens(), root(), &GrubTheme::ONE, "size.nothing + 4").expect_err("no such size");

    assert!(err.to_string().contains("size.nothing"), "{err}");
}

/// A picture of the Plymouth theme, at 1 or 2.
fn plymouth_picture(name: &str, scale: u32) -> (u32, u32) {
    let file = if scale == 2 {
        format!("{name}@2x.png")
    } else {
        format!("{name}.png")
    };
    super::png_size(&root().join("system/files/plymouth/kubaos").join(file)).expect("a picture boot-pictures.ts cuts")
}

#[test]
fn the_prompts_pictures_are_the_sizes_the_script_lays_them_out_at() {
    let tokens = tokens();
    let size = |name: &str| u32::from(tokens.size[name]);
    let glow = u32::from(tokens.focus.far);

    for s in [1, 2] {
        let field = ((size("password") + 2 * glow) * s, (size("control_md") + 2 * glow) * s);
        for name in ["field-lit", "field-error", "field-busy"] {
            assert_eq!(
                plymouth_picture(name, s),
                field,
                "{name} at {s}: rerun `just boot-pictures`"
            );
        }
        for name in ["empty-lit", "empty-error", "typed-lit-1", "typed-busy-1"] {
            assert_eq!(plymouth_picture(name, s).1, size("control_md") * s, "{name} at {s}");
        }
        for name in ["note-hint", "note-caps", "note-busy", "note-wrong"] {
            assert_eq!(plymouth_picture(name, s).1, size("keycap") * s, "{name} at {s}");
        }
    }
}
