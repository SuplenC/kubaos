-- The active window's tube and glow (`config/hypr/focus.lua`), as
-- `config/hypr/looks.lua` sets them, under plain Lua against a stand-in for
-- `hl`.
--
--   lua5.5 test/lua/focus_test.lua REPO [TOKENS]
--
-- TOKENS is the directory holding the generated tokens.lua: an installed
-- ~/.config/hypr, or REPO/config/hypr (the default) after `just tokens`.
-- Prints an ok or FAIL line per test and exits 1 when any fails.

local repo = assert(arg[1], "usage: lua5.5 test/lua/focus_test.lua REPO [TOKENS]")
package.path = repo .. "/config/hypr/?.lua;" .. package.path

-- focus.lua's require("tokens") gets this one, whichever directory it is in.
local tokens = dofile((arg[2] or (repo .. "/config/hypr")) .. "/tokens.lua")
package.loaded.tokens = tokens
local colors = require("colors")
colors.path = "/nonexistent"

local failed = 0

local function test(name, fn)
  local ok, err = pcall(fn)
  if ok then
    print("ok   " .. name)
  else
    failed = failed + 1
    print("FAIL " .. name .. ": " .. tostring(err))
  end
end

local function same(actual, expected, what)
  if actual ~= expected then
    error(string.format("%s: got %q, want %q", what, tostring(actual), tostring(expected)), 2)
  end
end

local function alpha(value)
  return string.format("%02x", math.floor(value * 255 + 0.5))
end

-- looks.lua loaded against a stand-in for `hl`: every config key set, by its
-- dotted name, every animation by its leaf, and the events listened to.
local function looks()
  local w = { set = {}, animations = {}, events = 0 }
  local function walk(prefix, value)
    if type(value) ~= "table" then
      w.set[prefix] = value
      return
    end
    for key, inner in pairs(value) do
      walk(prefix == "" and key or prefix .. "." .. key, inner)
    end
  end
  _G.hl = {
    config = function(t)
      walk("", t)
    end,
    animation = function(spec)
      w.animations[spec.leaf] = spec
    end,
    curve = function() end,
    on = function()
      w.events = w.events + 1
    end,
  }
  _G.dot = {}
  package.loaded.focus = nil
  dofile(repo .. "/config/hypr/looks.lua")
  return w
end

local palette = colors.defaults

test("the active window's tube is primary, and its glow the near glow", function()
  local w = looks()

  same(w.set["general.col.active_border"], colors.rgba(palette.primary, "ff"), "tube")
  same(w.set["group.col.border_active"], colors.rgba(palette.primary, "ff"), "a group's tube")
  same(w.set["decoration.shadow.color"], colors.rgba(palette.primary, alpha(tokens.focus.near_opacity)), "glow")
  same(w.set["decoration.shadow.range"], tokens.focus.near, "reach")
  same(w.set["decoration.shadow.render_power"], 2, "falloff")
end)

test("inactive windows keep the neutral border and shadow", function()
  local w = looks()
  local border = colors.rgba(palette.surface_container_highest, alpha(tokens.opacity.window_border))

  same(w.set["general.col.inactive_border"], border, "border")
  same(w.set["group.col.border_inactive"], border, "a group's border")
  same(w.set["decoration.shadow.color_inactive"], colors.rgba(palette.shadow, alpha(tokens.opacity.window_shadow)), "shadow")
end)

test("focus moving only fades the border and the shadow, over short", function()
  local w = looks()

  same(w.events, 0, "events listened to")
  for _, leaf in ipairs({ "border", "fadeShadow" }) do
    same(w.animations[leaf].enabled, true, leaf .. " on")
    same(w.animations[leaf].speed * 100, tokens.duration.short, leaf .. "'s length")
  end
end)

test("reloading the colours paints the active window in the new ones", function()
  local w = looks()

  local default, colors_load = palette.primary, colors.load
  colors.load = function()
    return setmetatable({ primary = "#8e4e00" }, { __index = palette })
  end
  _G.dot.reload_colors()
  colors.load = colors_load

  same(default ~= "#8e4e00", true, "a different primary")
  same(w.set["general.col.active_border"], colors.rgba("#8e4e00", "ff"), "tube")
end)

os.exit(failed == 0 and 0 or 1, true)
