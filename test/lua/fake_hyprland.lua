-- A small stand-in for Hyprland's Lua API (`hl`), enough for
-- `config/hypr/workspaces.lua`: screens, workspaces, windows, focus, the
-- dispatchers that module uses and the events it listens to, one-shot timers,
-- and workspace rules as far as `persistent` and `monitor` go. Workspaces
-- that are empty, shown nowhere and not persistent go away, as Hyprland's do.
-- Objects read the world live, as Hyprland's do, so a workspace renumbered
-- keeps its object.
--
-- Time runs as in Hyprland's event loop. Each thing the test makes happen
-- (a screen plugged in, a window opened, a bind run) is one turn: the Lua it
-- calls runs nested inside it, and once it returns, the work Hyprland defers
-- with `doLater` runs (applying the workspace rules, adding or removing the
-- fallback output), then the timers due on the next turn (`IDLE_MS`). Longer
-- timers run only when the test lets them (`tick()`, `settle()`).
--
-- A screen arrives as Hyprland brings one (`CMonitor::onConnect`): it shows a
-- new workspace under the lowest free number, takes back the workspaces that
-- last lived on its connector and, when it is the only real screen, those no
-- screen holds, shows the workspace it showed when it went, and only then
-- does `monitor.added` fire, while it still sits at 0,0; the layout is
-- arranged afterwards and `monitor.layout_changed` fires. The last real
-- screen going leaves its workspaces on no screen and brings the `FALLBACK`
-- output, which goes again once a real screen is back. Focus moving to a
-- screen fires `monitor.focused`, as Hyprland's does. A pinned window follows
-- its screen from the workspace it showed to the one it shows next
-- (`CMonitor::changeWorkspace`), and counts on each in turn. A config reload
-- starts a new Lua state (`reload()`). `events` lists the socket events a
-- move or a renumber would send the bar, in order, and `commands` what
-- `hl.exec_cmd` ran.

local F = {}
F.__index = F

-- The output Hyprland adds while no real screen is plugged in.
F.FALLBACK = "FALLBACK"

-- Timers this short run on the turn after the one that set them.
F.IDLE_MS = 1

function F.new()
  local world = setmetatable({
    monitors = {},
    workspaces = {},
    windows = {},
    rules = {},
    handlers = {},
    timers = {},
    later = {},
    hidden = {},
    remembered = {},
    depth = 0,
    draining = false,
    refresh_queued = false,
    focused = nil,
    next_monitor_id = 0,
    next_window = 1,
    renumbered = 0,
    moves = 0,
    -- The layout messages dispatched (`hl.dsp.layout`), in order: dwindle's preselects, and the
    -- workspace each went to: the special one open on the focused screen, as
    -- `CLayoutManager::layoutMsg` sends it there first, else "shown".
    layout_messages = {},
    layout_targets = {},
    -- The pointer: a focus warps it (`{ warped = what }`), `hl.dsp.cursor.move` puts it.
    cursor = { x = 0, y = 0 },
    -- The options `hl.config` set, by section, and `dwindle.use_active_for_splits` at each move
    -- of a window to a workspace.
    config = { dwindle = { use_active_for_splits = true } },
    splits_by_active = {},
    events = {},
    commands = {},
  }, F)
  world.hl = world:api()
  return world
end

-- Runs `fn` as Hyprland runs a dispatch: when it is the outermost, the
-- deferred work and the next turn's timers follow it.
function F:step(fn, ...)
  self.depth = self.depth + 1
  local results = table.pack(fn(...))
  self.depth = self.depth - 1
  if self.depth == 0 and not self.draining then
    self.draining = true
    self:drain()
    self.draining = false
  end
  return table.unpack(results, 1, results.n)
end

-- The `doLater` work in the order it was queued, then each timer of
-- `IDLE_MS` or less, until nothing is left.
function F:drain()
  while true do
    local job = table.remove(self.later, 1)
    if job then
      self:step(job)
    else
      local timer = nil
      for _, candidate in ipairs(self.timers) do
        if candidate.enabled and not candidate.fired and candidate.timeout <= F.IDLE_MS then
          timer = candidate
          break
        end
      end
      if not timer then
        return
      end
      timer.fired = true
      self:step(timer.callback)
    end
  end
end

function F:defer(job)
  self.later[#self.later + 1] = job
end

-- Hyprland applies changed workspace rules once, after the dispatch that
-- changed them returns.
function F:schedule_refresh()
  if self.refresh_queued then
    return
  end
  self.refresh_queued = true
  self:defer(function()
    self.refresh_queued = false
    self:refresh()
  end)
end

function F:monitor_record(name)
  for _, record in ipairs(self.monitors) do
    if record.name == name then
      return record
    end
  end
  return nil
end

function F:workspace_record(id)
  for _, record in ipairs(self.workspaces) do
    if record.id == id then
      return record
    end
  end
  return nil
end

function F:fire(event, ...)
  local args = table.pack(...)
  self:step(function()
    for _, handler in ipairs(self.handlers[event] or {}) do
      handler(table.unpack(args, 1, args.n))
    end
  end)
end

-- Focus moves to a screen, and `monitor.focused` fires when it is another.
function F:set_focused(record)
  if record == self.focused then
    return
  end
  self.focused = record
  if record then
    self:fire("monitor.focused", self:monitor_object(record))
  end
end

function F:window_count(record)
  local count = 0
  for _, window in ipairs(self.windows) do
    if window.workspace == record then
      count = count + 1
    end
  end
  return count
end

-- `CMonitor::changeWorkspace`: the screen shows `record`, and every pinned
-- window on the workspace it showed goes with it. Hyprland reports each such
-- window's move (`window.move_to_workspace`) before the layout takes it off
-- the old workspace, so the counts are still those of before the switch.
function F:change_view(monitor, record)
  local old = monitor.active
  monitor.active = record
  if not old or old == record then
    return
  end
  for _, window in ipairs(self.windows) do
    if window.pinned and window.workspace == old then
      self:fire("window.move_to_workspace", self:window_object(window), self:workspace_object(record))
      window.workspace = record
    end
  end
end

-- Whether a window is on the special workspace `name`.
function F:holds_special(name)
  for _, window in ipairs(self.windows) do
    if window.workspace and window.workspace.special == name then
      return true
    end
  end
  return false
end

function F:shown(record)
  for _, monitor in ipairs(self.monitors) do
    if monitor.active == record then
      return true
    end
  end
  return false
end

-- Empty workspaces shown nowhere go away, unless persistent.
function F:cleanup()
  local kept = {}
  for _, record in ipairs(self.workspaces) do
    if self:window_count(record) > 0 or self:shown(record) or record.persistent then
      kept[#kept + 1] = record
    end
  end
  self.workspaces = kept
end

function F:create(id, monitor)
  local record = { id = id, monitor = monitor }
  self.workspaces[#self.workspaces + 1] = record
  self:fire("workspace.created", self:workspace_object(record))
  return record
end

-- The screen an enabled rule binds workspace `id` to, if any.
function F:bound(id)
  for _, rule in ipairs(self.rules) do
    if rule.enabled and rule.monitor and tonumber(rule.workspace) == id then
      return rule.monitor
    end
  end
  return nil
end

-- The lowest number no workspace has and no rule binds to another screen
-- than `monitor`, as Hyprland picks a new screen's workspace and the one that
-- fills a gap.
function F:lowest_free(monitor)
  local id = 1
  while self:workspace_record(id) or (self:bound(id) and self:bound(id) ~= monitor.name) do
    id = id + 1
  end
  return id
end

-- Shows another workspace on a screen whose shown one moved away: any other on
-- it, or a new one under the lowest free number.
function F:refill(monitor)
  for _, record in ipairs(self.workspaces) do
    if record.monitor == monitor and record ~= monitor.active then
      self:change_view(monitor, record)
      return
    end
  end
  self:change_view(monitor, self:create(self:lowest_free(monitor), monitor))
end

-- `moveWorkspaceToMonitor`: the screen it leaves shows another when it
-- showed this one.
function F:move_workspace(record, monitor)
  if record.monitor == monitor then
    return
  end
  local from = record.monitor
  record.monitor = monitor
  self.moves = self.moves + 1
  if from and from.active == record then
    self:refill(from)
  end
end

-- Hyprland's refresh after a workspace rule changes: each enabled persistent
-- rule whose screen is plugged in has its workspace there, created or moved,
-- and every other workspace loses its persistence.
function F:refresh()
  local persistent = {}
  for _, rule in ipairs(self.rules) do
    local monitor = rule.enabled and rule.persistent and self:monitor_record(rule.monitor)
    if monitor then
      local id = tonumber(rule.workspace)
      local record = self:workspace_record(id) or self:create(id, monitor)
      self:move_workspace(record, monitor)
      persistent[record] = true
    end
  end
  for _, record in ipairs(self.workspaces) do
    record.persistent = persistent[record] or nil
  end
  self:cleanup()
end

-- `hl.workspace_rule`: merged into the first enabled rule for the same
-- workspace, as Hyprland's `replaceOrAdd` does, else added; applied once the
-- dispatch returns.
function F:workspace_rule(options)
  local rule = nil
  for _, candidate in ipairs(self.rules) do
    if candidate.enabled and candidate.workspace == options.workspace then
      rule = candidate
      break
    end
  end
  if not rule then
    rule = { workspace = options.workspace, enabled = true }
    self.rules[#self.rules + 1] = rule
  end
  if options.monitor then
    rule.monitor = options.monitor
  end
  if options.persistent ~= nil then
    rule.persistent = options.persistent
  end
  self:schedule_refresh()
  local world = self
  return {
    set_enabled = function(_, enabled)
      rule.enabled = enabled
      world:schedule_refresh()
    end,
    is_enabled = function() return rule.enabled end,
  }
end

-- `hl.timer`: a one-shot timer. Hyprland refuses a timeout of 0.
function F:timer(callback, options)
  assert(options.timeout > 0, "hl.timer: opts.timeout must be > 0")
  local timer = { callback = callback, timeout = options.timeout, enabled = true, fired = false }
  self.timers[#self.timers + 1] = timer
  return {
    set_enabled = function(_, enabled) timer.enabled = enabled end,
    is_enabled = function() return timer.enabled end,
    set_timeout = function(_, timeout) timer.timeout = timeout end,
  }
end

function F:monitor_object(record)
  if not record then
    return nil
  end
  local world = self
  return setmetatable({}, {
    __index = function(_, key)
      if key == "name" then return record.name end
      if key == "description" then return record.description end
      if key == "id" then return record.id end
      if key == "x" then return record.x end
      if key == "y" then return record.y end
      if key == "is_mirror" then return false end
      if key == "focused" then return world.focused == record end
      if key == "active_workspace" then return world:workspace_object(record.active) end
      -- A handle, as Hyprland's Lua gives one: an empty special workspace is destroyed as it
      -- closes, and nothing of it can be read after.
      if key == "active_special_workspace" then
        local name = record.special
        if not name then
          return nil
        end
        return setmetatable({}, {
          __index = function(_, field)
            if record.special ~= name and not world:holds_special(name) then
              return nil
            end
            return ({ id = -98, name = name, special = true })[field]
          end,
        })
      end
      if key == "set_workspace" then
        return function(_, options)
          local target = world:workspace_record(tonumber(options.workspace))
          if target then
            if target.monitor ~= record then
              world.moves = world.moves + 1
            end
            target.monitor = record
            world:change_view(record, target)
            world:cleanup()
          end
        end
      end
      return nil
    end,
  })
end

function F:workspace_object(record)
  if not record then
    return nil
  end
  local world = self
  return setmetatable({}, {
    __index = function(_, key)
      if key == "id" then return record.id end
      if key == "name" then return tostring(record.id) end
      if key == "special" then return false end
      if key == "monitor" then return world:monitor_object(record.monitor) end
      if key == "windows" then return world:window_count(record) end
      return nil
    end,
  })
end

function F:window_object(window)
  if not window then
    return nil
  end
  local world = self
  return setmetatable({}, {
    __index = function(_, key)
      if key == "address" then return window.address end
      if key == "workspace" then return world:workspace_object(window.workspace) end
      if key == "pinned" then return window.pinned == true end
      return nil
    end,
  })
end

-- A monitor selector: a connector, or l/r/u/d by the screens' order left to
-- right (they all sit in one row here).
function F:select_monitor(selector)
  local directions = { l = -1, r = 1 }
  local step = directions[selector]
  if not step then
    return self:monitor_record(selector)
  end
  local order = {}
  for _, record in ipairs(self.monitors) do
    order[#order + 1] = record
  end
  table.sort(order, function(a, b) return a.x < b.x end)
  for index, record in ipairs(order) do
    if record == self.focused then
      return order[index + step]
    end
  end
  return nil
end

function F:active_window()
  local active = self.focused and self.focused.active
  for index = #self.windows, 1, -1 do
    if self.windows[index].workspace == active then
      return self.windows[index]
    end
  end
  return nil
end

function F:window_record(address)
  for _, window in ipairs(self.windows) do
    if window.address == address then
      return window
    end
  end
  return nil
end

function F:focus_workspace(id)
  local record = self:workspace_record(id)
  if record then
    self:set_focused(record.monitor)
  else
    record = self:create(id, self.focused)
  end
  self:change_view(record.monitor, record)
  self:cleanup()
end

function F:apply(action)
  local kind, args = action.kind, action.args
  if kind == "focus" then
    if args.monitor then
      self:set_focused(self:select_monitor(args.monitor) or self.focused)
      self.cursor = { warped = self.focused and self.focused.name }
    elseif args.workspace then
      self:focus_workspace(tonumber(args.workspace))
    elseif args.window then
      local window = self:window_record((args.window:gsub("^address:", "")))
      if window then
        self:set_focused(window.workspace.monitor)
        self:change_view(window.workspace.monitor, window.workspace)
        self.cursor = { warped = window.address }
      end
    end
  elseif kind == "cursor.move" then
    -- `Actions::moveCursor` moves it as the mouse would, and `misc:mouse_move_focuses_monitor`
    -- (on unless set) focuses the screen it lands on: the screens stand in a row by their `x`.
    self.cursor = { x = args.x, y = args.y }
    local under = nil
    for _, monitor in ipairs(self.monitors) do
      if monitor.name ~= F.FALLBACK and monitor.x <= args.x and (not under or monitor.x > under.x) then
        under = monitor
      end
    end
    if under then
      self:set_focused(under)
    end
  elseif kind == "workspace.toggle_special" then
    -- On the focused screen, as `Actions::toggleSpecial`: open it, or close it when it is open.
    local name = "special:" .. args.name
    self.focused.special = self.focused.special ~= name and name or nil
  elseif kind == "workspace.move" then
    local record = args.workspace and self:workspace_record(tonumber(args.workspace)) or self.focused.active
    local target = self:select_monitor(args.monitor)
    local from = record.monitor
    if from ~= target then
      self.moves = self.moves + 1
    end
    self.events[#self.events + 1] = "moveworkspacev2>>" .. record.id .. "," .. record.id .. "," .. target.name
    record.monitor = target
    -- `moveWorkspaceToMonitor` fills the gap on the screen it leaves first, so
    -- that screen's pinned windows stay there, then shows it on the other.
    if from.active == record then
      self:refill(from)
    end
    self:change_view(target, record)
    self:cleanup()
  elseif kind == "workspace.change_id" then
    local record = self:workspace_record(tonumber(args.workspace))
    assert(record and not self:workspace_record(args.id), "change_id onto a taken id")
    self.events[#self.events + 1] = "changeworkspaceid>>" .. record.id .. "," .. args.id
    record.id = args.id
    self.renumbered = self.renumbered + 1
  elseif kind == "window.move" and args.x then
    -- An exact move: a floating window placed in the layout, recorded as the place it is given.
    local window = self:window_record((args.window:gsub("^address:", "")))
    if window then
      window.at = { args.x, args.y }
    end
  elseif kind == "window.move" and tostring(args.workspace):match("^special:") then
    -- A special workspace: the window leaves its workspace for one no screen shows.
    local window = self:window_record((args.window:gsub("^address:", "")))
    if window then
      self.passed = (self.passed or 0) + 1
      window.workspace = { id = -1, special = args.workspace, monitor = window.workspace.monitor }
    end
  elseif kind == "window.move" then
    local window = self:window_record((args.window:gsub("^address:", "")))
    local id = tonumber(args.workspace)
    -- `Actions::moveToWorkspace` does nothing for a window already there.
    if not window or window.workspace.id == id then
      return
    end
    local record = self:workspace_record(id) or self:create(id, self.focused)
    -- `CWindow::moveToWorkspace` reports the move before the layout takes the
    -- window off its old workspace, and before the follow, so the counts are
    -- still those of before the move.
    self:fire("window.move_to_workspace", self:window_object(window), self:workspace_object(record))
    self.splits_by_active[#self.splits_by_active + 1] = self.config.dwindle.use_active_for_splits
    window.workspace = record
    if args.follow then
      self:focus_workspace(id)
    end
    self:cleanup()
  elseif kind == "layout" then
    self.layout_messages[#self.layout_messages + 1] = args
    self.layout_targets[#self.layout_targets + 1] = self.focused and self.focused.special or "shown"
  elseif kind == "window.close" then
    local window = self:window_record((args.window:gsub("^address:", "")))
    if window then
      self:close_window(window)
    end
  else
    error("the fake has no dispatcher " .. kind)
  end
end

function F:api()
  local world = self
  local function dsp(kind)
    return function(args)
      return { kind = kind, args = args or {} }
    end
  end
  return {
    dsp = {
      focus = dsp("focus"),
      cursor = { move = dsp("cursor.move") },
      workspace = {
        move = dsp("workspace.move"),
        change_id = dsp("workspace.change_id"),
        toggle_special = function(name) return { kind = "workspace.toggle_special", args = { name = name } } end,
      },
      window = { move = dsp("window.move"), close = dsp("window.close") },
      layout = dsp("layout"),
    },
    workspace_rule = function(options) return world:workspace_rule(options) end,
    timer = function(callback, options) return world:timer(callback, options) end,
    exec_cmd = function(command) world.commands[#world.commands + 1] = command end,
    config = function(settings)
      for section, values in pairs(settings) do
        world.config[section] = world.config[section] or {}
        for name, value in pairs(values) do
          world.config[section][name] = value
        end
      end
    end,
    get_config = function(key)
      local section, name = key:match("^([^.]+)%.(.+)$")
      return world.config[section] and world.config[section][name]
    end,
    get_cursor_pos = function()
      return world.cursor.x and { x = world.cursor.x, y = world.cursor.y } or nil
    end,
    dispatch = function(action)
      if type(action) == "function" then
        world:step(action)
      else
        world:apply(action)
      end
    end,
    on = function(event, handler)
      world.handlers[event] = world.handlers[event] or {}
      table.insert(world.handlers[event], handler)
    end,
    get_monitors = function()
      local objects = {}
      for _, record in ipairs(world.monitors) do
        if not world.hidden[record.name] then
          objects[#objects + 1] = world:monitor_object(record)
        end
      end
      return objects
    end,
    get_monitor = function(selector) return world:monitor_object(world:select_monitor(selector)) end,
    get_active_monitor = function() return world:monitor_object(world.focused) end,
    get_workspaces = function()
      local objects = {}
      for _, record in ipairs(world.workspaces) do
        objects[#objects + 1] = world:workspace_object(record)
      end
      return objects
    end,
    get_workspace = function(id) return world:workspace_object(world:workspace_record(id)) end,
    get_active_workspace = function() return world:workspace_object(world.focused and world.focused.active) end,
    get_active_window = function() return world:window_object(world:active_window()) end,
    get_windows = function()
      local objects = {}
      for _, window in ipairs(world.windows) do
        objects[#objects + 1] = world:window_object(window)
      end
      return objects
    end,
    get_window = function(selector)
      return world:window_object(world:window_record((selector:gsub("^address:", ""))))
    end,
  }
end

-- What the tests drive: plugging screens in and out, opening windows,
-- reloading the config.

-- The timers set so far fire, in the order they were set; one set while
-- firing waits for the next tick.
function F:tick()
  local due = #self.timers
  for index = 1, due do
    local timer = self.timers[index]
    if timer.enabled and not timer.fired then
      timer.fired = true
      self:step(timer.callback)
    end
  end
end

-- Every timer due fires, those set while firing included.
function F:settle()
  local fired = 0
  while fired < #self.timers do
    fired = #self.timers
    self:tick()
  end
end

-- `hyprctl reload`: Hyprland clears the workspace rules, cancels every Lua
-- timer and runs the config in a new Lua state, where `load()` brings the
-- module in again, then fires `config.reloaded`.
function F:reload(load)
  return self:step(function()
    for _, timer in ipairs(self.timers) do
      timer.enabled = false
    end
    self.rules = {}
    self.handlers = {}
    self:schedule_refresh()
    local module = load()
    self:fire("config.reloaded")
    return module
  end)
end

function F:real_monitors()
  local count = 0
  for _, record in ipairs(self.monitors) do
    if record.name ~= F.FALLBACK then
      count = count + 1
    end
  end
  return count
end

-- A screen arrives as `CMonitor::onConnect` brings it, and `monitor.added`
-- fires before the layout is arranged.
function F:attach(name, description)
  return self:step(function()
    local record = { name = name, description = description, id = self.next_monitor_id, x = 0, y = 0 }
    self.next_monitor_id = self.next_monitor_id + 1
    self.monitors[#self.monitors + 1] = record
    -- The pass that puts persistent workspaces on their screens is queued
    -- first, ahead of any rule a handler changes.
    self:schedule_refresh()
    record.active = self:create(self:lowest_free(record), record)
    local alone = self:real_monitors() == 1 and name ~= F.FALLBACK
    for _, workspace in ipairs(self.workspaces) do
      local returning = workspace.last_monitor == name
      if returning or (alone and not workspace.monitor) then
        self:move_workspace(workspace, record)
        if returning then
          workspace.last_monitor = nil
        end
      end
    end
    if not self.focused then
      self:set_focused(record)
    end
    local remembered = self.remembered[name] and self:workspace_record(self.remembered[name])
    if remembered then
      self:move_workspace(remembered, record)
      record.active = remembered
    end
    self:cleanup()
    self:fire("monitor.added", self:monitor_object(record))
    if name ~= F.FALLBACK and self:monitor_record(F.FALLBACK) then
      self:defer(function() self:detach(F.FALLBACK) end)
    end
    return record
  end)
end

-- Hyprland's arrange: the screen takes its place and `monitor.layout_changed`
-- fires.
function F:arrange(name, x, y)
  self:step(function()
    local record = self:monitor_record(name)
    record.x, record.y = x or 0, y or 0
    self:fire("monitor.layout_changed")
  end)
end

-- A screen plugged in and arranged at `x`, `y`, with the time to settle.
function F:plug(name, description, x, y)
  self:attach(name, description)
  self:arrange(name, x, y)
  self:settle()
end

-- Hyprland marks the screen's workspaces as last living there, moves them to
-- the first other screen in its list (`backup` names another), and when the
-- screen had focus, shows the workspace it showed on the backup and focuses
-- the backup, with the screen's own view already cleared; then fires
-- `monitor.removed` while it still lists the screen, and takes it off the
-- list. With no other screen the workspaces are left on none, and the
-- fallback output comes.
function F:detach(name, backup_name)
  self:step(function()
    local record = self:monitor_record(name)
    local backup = backup_name and self:monitor_record(backup_name)
    for _, other in ipairs(self.monitors) do
      if other ~= record then
        backup = backup or other
      end
    end
    for _, workspace in ipairs(self.workspaces) do
      if workspace.monitor == record or not workspace.monitor then
        workspace.last_monitor = workspace.last_monitor or name
        workspace.monitor = backup or workspace.monitor
      end
    end
    if record.active then
      self.remembered[name] = record.active.id
    end
    if self.focused == record and record.active and backup then
      backup.active = record.active
    end
    record.active = nil
    if self.focused == record then
      if backup then
        self:set_focused(backup)
      else
        self.focused = nil
      end
    end
    self:cleanup()
    self:fire("monitor.removed", self:monitor_object(record))
    local kept = {}
    for _, other in ipairs(self.monitors) do
      if other ~= record then
        kept[#kept + 1] = other
      end
    end
    self.monitors = kept
    for _, workspace in ipairs(self.workspaces) do
      if workspace.monitor == record then
        workspace.monitor = nil
      end
    end
    if #self.monitors == 0 and name ~= F.FALLBACK then
      self:defer(function() self:attach(F.FALLBACK, "") end)
    end
  end)
end

-- A screen unplugged, with the time to settle.
function F:unplug(name, backup_name)
  self:detach(name, backup_name)
  self:settle()
end

-- A window on the focused screen's shown workspace, focused.
function F:open_window()
  return self:step(function()
    local window = { address = string.format("0x%x", self.next_window), workspace = self.focused.active }
    self.next_window = self.next_window + 1
    self.windows[#self.windows + 1] = window
    self:fire("window.open", self:window_object(window))
    return window
  end)
end

-- A window on workspace `id`, created on `monitor_name` if it doesn't exist,
-- without an event: a window that was there before the module loaded.
function F:window_on(id, monitor_name)
  local record = self:workspace_record(id) or self:create(id, self:monitor_record(monitor_name))
  local window = { address = string.format("0x%x", self.next_window), workspace = record }
  self.next_window = self.next_window + 1
  self.windows[#self.windows + 1] = window
  return window
end

-- A window unmapped: `window.close` fires while it still counts on its
-- workspace, then it leaves it. An X11 app closing to the tray stops here.
function F:unmap_window(window)
  self:step(function()
    self:fire("window.close", self:window_object(window))
    local kept = {}
    for _, other in ipairs(self.windows) do
      if other ~= window then
        kept[#kept + 1] = other
      end
    end
    self.windows = kept
    self:cleanup()
  end)
end

-- A window closed: unmapped, and destroyed once its close animation is done.
function F:close_window(window)
  self:step(function()
    self:unmap_window(window)
    self:defer(function() self:fire("window.destroy", self:window_object(window)) end)
  end)
end

-- A window pinned, or unpinned with `pinned` false, and `window.pin` fired.
function F:pin(window, pinned)
  self:step(function()
    window.pinned = pinned ~= false
    self:fire("window.pin", self:window_object(window))
  end)
end

function F:focus_monitor(name)
  self:step(function()
    self:set_focused(self:monitor_record(name))
  end)
end

-- The ids on a screen, in order.
function F:ids_on(name)
  local ids = {}
  for _, record in ipairs(self.workspaces) do
    if record.monitor and record.monitor.name == name then
      ids[#ids + 1] = record.id
    end
  end
  table.sort(ids)
  return ids
end

function F:shown_on(name)
  local record = self:monitor_record(name)
  return record and record.active and record.active.id
end

-- The enabled persistent rules, as "id@connector" in id order.
function F:kept()
  local rows = {}
  for _, rule in ipairs(self.rules) do
    if rule.enabled and rule.persistent then
      rows[#rows + 1] = { id = tonumber(rule.workspace), text = rule.workspace .. "@" .. rule.monitor }
    end
  end
  table.sort(rows, function(left, right) return left.id < right.id end)
  local result = {}
  for _, row in ipairs(rows) do
    result[#result + 1] = row.text
  end
  return result
end

-- How many rules, enabled or not, name `workspace`.
function F:rules_for(workspace)
  local count = 0
  for _, rule in ipairs(self.rules) do
    if rule.workspace == workspace then
      count = count + 1
    end
  end
  return count
end

-- Every rule, enabled or not, as "id@connector" in id order, "(off)" after a
-- disabled one.
function F:all_rules()
  local rows = {}
  for _, rule in ipairs(self.rules) do
    local text = rule.workspace .. "@" .. tostring(rule.monitor) .. (rule.enabled and "" or "(off)")
    rows[#rows + 1] = { id = tonumber(rule.workspace), text = text }
  end
  table.sort(rows, function(left, right)
    if left.id ~= right.id then
      return left.id < right.id
    end
    return left.text < right.text
  end)
  local result = {}
  for _, row in ipairs(rows) do
    result[#result + 1] = row.text
  end
  return result
end

return F
