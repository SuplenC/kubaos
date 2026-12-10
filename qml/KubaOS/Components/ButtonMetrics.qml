pragma Singleton

import QtQuick
import KubaOS.Components as K

// What `Button` and `IconButton` share: each size's measures, all from the scale, and each kind's
// colours in each state, every one a role computed from the live tone.
QtObject {
    id: metrics

    // A size's height, label style, icon, gap between icon and label, padding at the sides of every
    // kind with a fill and of a text one, which has no edge to keep the label from, and the least
    // width of every kind with a box, its label centred in it.
    function of(size: string): var {
        switch (size) {
        case "Sm":
            return {
                height: Tokens.size.control_sm,
                label: Tokens.type.button_small,
                icon: Tokens.type.button_small.icon,
                gap: Tokens.space.s4,
                padding: Tokens.space.s12,
                textPadding: Tokens.space.s12,
                least: Tokens.size.button_least_sm
            };
        case "Lg":
            return {
                height: Tokens.size.control_lg,
                label: Tokens.type.button_large,
                icon: Tokens.type.button_large.icon,
                gap: Tokens.space.s8,
                padding: Tokens.space.s20,
                textPadding: Tokens.space.s16,
                least: Tokens.size.button_least_lg
            };
        default:
            return {
                height: Tokens.size.control_md,
                label: Tokens.type.button,
                icon: Tokens.type.button.icon,
                gap: Tokens.space.s8,
                padding: Tokens.space.s16,
                textPadding: Tokens.space.s12,
                least: Tokens.size.button_least_md
            };
        }
    }

    // A label button's colours, `kind` in `colour` (`Accent`, `Sharing` on a Tonal or Text button,
    // `Error` on a Text one; any other kind keeps the accent's): its fill for `ControlFace` (null
    // for a Text button, which takes the state layer), its ink, the line inside its edge where it
    // has roles of its own (`FocusRing.line`), the tone it lights in, and what it fills with as it
    // is held. `kubaos-ui`'s `button::colours`, from `docs/design/components/button.md`.
    function colours(kind: string, colour: string): var {
        const c = Tokens.color;
        const steady = (rest, pressed) => ({
                rest,
                lit: rest,
                litOff: rest,
                pressed
            });
        const ink = (rest, lit) => ({
                rest,
                lit,
                litOff: rest
            });
        const burning = (rest, lit, pressed, line, glass, label) => ({
                fill: {
                    rest,
                    lit,
                    litOff: lit,
                    pressed
                },
                ink: ink(label, label),
                line: [line, glass],
                tone: metrics.tone(kind),
                hold: [line, label]
            });
        if (kind === "Tonal" && colour === "Sharing")
            return {
                fill: steady(c.sharing_container, c.sharing_container_pressed),
                ink: ink(c.on_sharing_container_rest, c.on_sharing_container),
                line: null,
                tone: "sharing",
                hold: [c.sharing, c.on_sharing]
            };
        if (kind === "Text" && colour === "Sharing")
            return {
                fill: null,
                ink: ink(c.sharing_rest, c.sharing_lit),
                line: null,
                tone: "sharing",
                hold: [c.sharing, c.on_sharing]
            };
        if (kind === "Text" && colour === "Error")
            return {
                fill: null,
                ink: ink(c.error_rest, c.error_lit),
                line: null,
                tone: "error",
                hold: [c.error, c.on_error]
            };
        switch (kind) {
        case "Tonal":
            return {
                fill: steady(c.secondary_container, c.secondary_container_pressed),
                ink: ink(c.on_secondary_container_rest, c.on_secondary_container),
                line: null,
                tone: "accent",
                hold: [c.primary, c.on_primary]
            };
        case "Text":
            return {
                fill: null,
                ink: ink(c.primary_rest, c.primary_lit),
                line: null,
                tone: "accent",
                hold: [c.primary, c.on_primary]
            };
        case "Danger":
            return burning(c.burn_error, c.burn_error_lit, c.burn_error_pressed, c.burn_error_line, c.burn_error_glass, c.on_burn_error);
        case "Success":
            return burning(c.burn_success, c.burn_success_lit, c.burn_success_pressed, c.burn_success_line, c.burn_success_glass, c.on_burn_success);
        case "Warning":
            return burning(c.burn_warning, c.burn_warning_lit, c.burn_warning_pressed, c.burn_warning_line, c.burn_warning_glass, c.on_burn_warning);
        default:
            return {
                fill: steady(c.primary_fill, c.primary_fill_pressed),
                ink: ink(c.on_primary_fill, c.on_primary_fill_lit),
                line: [c.primary_fill_line, c.primary_fill_glass],
                tone: "accent",
                hold: [c.primary_fill_line, c.on_primary_fill]
            };
        }
    }

    // An icon button's fill (transparent for `Text`), its content colour, and the colour its
    // symbol shows in: the content's, or the dimmed one when disabled.
    function iconColours(kind: string, enabled: bool): var {
        const c = Tokens.color;
        const pair = kind === "Tonal" ? [c.secondary_container, c.on_secondary_container] : kind === "Text" ? ["transparent", c.primary] : kind === "Danger" ? [c.error, c.on_error] : kind === "Success" ? [c.burn_success, c.on_burn_success] : kind === "Warning" ? [c.burn_warning, c.on_burn_warning] : [c.primary, c.on_primary];
        if (enabled)
            return {
                fill: pair[0],
                content: pair[1],
                shown: pair[1]
            };
        return {
            fill: kind === "Text" ? "transparent" : K.Look.alpha(c.on_surface, Tokens.opacity.disabled_container),
            content: pair[1],
            shown: K.Look.alpha(c.on_surface, Tokens.opacity.disabled_content)
        };
    }

    // The tone a kind lights in: `kubaos-ui`'s `Kind::tone`. A burning kind burns on its fixed
    // tone, the others light in the accent.
    function tone(kind: string): string {
        switch (kind) {
        case "Danger":
            return "burn_error";
        case "Success":
            return "burn_success";
        case "Warning":
            return "burn_warning";
        default:
            return "accent";
        }
    }

    // Whether a kind has a fill, so its line is the core inside the fill's edge: `Kind::filled`.
    function filled(kind: string): bool {
        return kind !== "Tonal" && kind !== "Text";
    }

    // How a kind's label and symbol glow while it is lit at night: `Kind::glow`. A Text button's
    // burn as a tube (`content`), a Filled button's letters take a tiny glow (`label`), and the
    // other kinds' none (``).
    function glow(kind: string): string {
        return kind === "Text" ? "content" : kind === "Filled" ? "label" : "";
    }
}
