-- The active window's neon focus, the components' focus tube on its border:
-- the border in `primary` and the tube's near glow outside it, drawn as the
-- window's shadow in `primary`. Inactive windows keep a neutral border and
-- shadow. Hyprland's border and shadow fades (looks.lua) light it as focus
-- arrives.

local tokens = require("tokens")
local colors = require("colors")

local M = {}

-- The near glow is Hyprland's own shadow falloff, `(1 - d / range) ^ power`,
-- one curve for every window's shadow, inactive ones' too.
M.shadow = { range = tokens.focus.near, power = 2 }

local function rgba(hex, opacity)
  return colors.rgba(hex, string.format("%02x", math.floor(opacity * 255 + 0.5)))
end

-- An inactive window's border and shadow.
function M.inactive(c)
  return {
    border = rgba(c.surface_container_highest, tokens.opacity.window_border),
    shadow = rgba(c.shadow, tokens.opacity.window_shadow),
  }
end

-- The active window's border and shadow.
function M.active(c)
  return {
    border = rgba(c.primary, 1),
    shadow = rgba(c.primary, tokens.focus.near_opacity),
  }
end

return M
