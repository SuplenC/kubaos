//! The tokens Hyprland draws with, `config/hypr/tokens.lua`: the durations and curves its
//! animations take, the gap its windows keep and the corner they round to, the near focus glow its
//! active window's shadow draws, and the opacities.
//!
//! # Owns
//!
//! - The module's text.
//!
//! # Not here
//!
//! - Using them: `config/hypr/looks.lua` and `config/hypr/focus.lua`.

use std::fmt::Write as _;
use std::io;
use std::path::Path;

use crate::model::Tokens;
use crate::target::BUILT_HEADER;
use crate::target::Kept;
use crate::target::Target;

/// `config/hypr/tokens.lua`.
#[derive(Debug)]
pub struct HyprTokens;

impl Target for HyprTokens {
    fn path(&self) -> &'static str {
        "config/hypr/tokens.lua"
    }

    fn kept(&self) -> Kept {
        Kept::Built
    }

    fn render(&self, tokens: &Tokens, _root: &Path) -> io::Result<String> {
        let focus = &tokens.focus;
        let floats = |values: &[f32]| values.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(", ");
        let mut out = String::new();
        for line in BUILT_HEADER {
            let _ = writeln!(out, "-- {line}");
        }
        out.push_str(
            "--\n\
             -- The design tokens Hyprland draws with, by their names in `design/tokens.toml`.\n\
             \n\
             return {\n\
             \x20 -- Durations in milliseconds.\n\
             \x20 duration = {\n",
        );
        for (name, duration) in &tokens.duration {
            let _ = writeln!(out, "    {name} = {},", duration.ms);
        }
        out.push_str("  },\n  -- Easing curves, as CSS cubic béziers: x1, y1, x2, y2.\n  easing = {\n");
        for (name, easing) in &tokens.easing {
            let _ = writeln!(out, "    {name} = {{ {} }},", floats(&easing.curve));
        }
        out.push_str(
            "  },\n\
             \x20 -- Lengths in logical pixels: what the windows keep from the bar, the screen's edges\n\
             \x20 -- and each other, and the corner every surface on the desktop has.\n\
             \x20 size = {\n",
        );
        let gap = tokens
            .size
            .get("gap")
            .ok_or_else(|| io::Error::other("size.gap isn't in the tokens"))?;
        let _ = writeln!(out, "    gap = {gap},");
        out.push_str("  },\n  radius = {\n");
        let _ = writeln!(out, "    surface = {},", tokens.radius.surface);
        out.push_str(
            "  },\n\
             \x20 -- The near focus glow, fading from its opacity at the tube to nothing at its reach\n\
             \x20 -- outside it, in logical pixels.\n\
             \x20 focus = {\n",
        );
        let _ = writeln!(out, "    near = {},", focus.near);
        let _ = writeln!(out, "    near_opacity = {:?},", focus.near_opacity);
        out.push_str(
            "  },\n\
             \x20 -- Opacities laid over a colour role.\n\
             \x20 opacity = {\n",
        );
        for (name, opacity) in &tokens.opacity {
            let _ = writeln!(out, "    {name} = {opacity:?},");
        }
        out.push_str("  },\n}\n");
        Ok(out)
    }
}
