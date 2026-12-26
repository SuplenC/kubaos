import QtQuick
import QtTest
import KubaOS.Components as K
import "../../config/quickshell/modules/overview/overview.js" as Model

// The Overview's rules (`modules/overview/overview.js`) on the mockup's desks
// (`design/mockups/src/pages/shell/overview-model.ts`): the portrait screen, the centre one and the
// laptop, each with its own group, and Studio's group waiting on the primary, the centre; and the
// laptop alone, every other group waiting under its own. The windows stand where dwindle tiles
// them, `size.gap` apart.
TestCase {
    id: suite

    name: "Overview"

    readonly property var m: ({
            margin: K.Tokens.space.s48,
            gutter: K.Tokens.space.s24,
            apart: K.Tokens.space.s32,
            label: K.Tokens.size.chip + K.Tokens.space.s8,
            bar: K.Tokens.size.bar,
            windowGap: K.Tokens.size.gap,
            snap: K.Tokens.scale.snap,
            snapLeast: K.Tokens.scale.snap_least,
            carried: K.Tokens.scale.carried,
            dropReach: K.Tokens.scale.drop_reach,
            dropSlot: K.Tokens.size.drop_slot,
            slotPad: K.Tokens.space.s16,
            slotInset: K.Tokens.space.s48,
            dpr: 1
        })

    readonly property var portrait: ({ name: "DP-1", x: 0, y: 0, width: 1080, height: 1920, own: 1, primary: false })
    readonly property var centre: ({ name: "DP-2", x: 1080, y: 480, width: 2560, height: 1440, own: 2, primary: true })
    readonly property var laptop: ({ name: "eDP-1", x: 3640, y: 720, width: 1920, height: 1200, own: 0, primary: false })

    // The room a screen's windows tile, and its halves: the first two of a workspace's windows.
    function area(screen) {
        return Model.tilingArea(screen.width, screen.height, suite.m);
    }

    function halves(rect) {
        return Model.halves(rect, K.Tokens.size.gap);
    }

    // A window on workspace `space` of `screen`, at `rect` on its desktop.
    function win(address, space, screen, rect, floating) {
        return {
            address,
            space,
            x: screen.x + rect.x,
            y: screen.y + K.Tokens.size.bar + rect.y,
            w: rect.w,
            h: rect.h,
            floating: floating === true,
            title: address,
            app: address
        };
    }

    // The three screens, everyday: the laptop's mail and music; the portrait's docs over lazygit,
    // Discord, btop; the centre's editor and terminal, the pull requests with Settings and a
    // floating Telegram, the game, and the files beside nvim over the video; Studio's two.
    function threeInput(full) {
        const p = suite.portrait;
        const c = suite.centre;
        const l = suite.laptop;
        const tall = suite.halves(suite.area(p));
        const wide = suite.halves(suite.area(c));
        const right = suite.halves(wide.second);
        const windows = [
            win("mail", 1, l, suite.area(l)),
            win("spotify", 2, l, suite.halves(suite.area(l)).first),
            win("telegram", 2, l, suite.halves(suite.area(l)).second),
            win("docs", 11, p, tall.first),
            win("git", 11, p, tall.second),
            win("discord", 12, p, suite.area(p)),
            win("btop", 13, p, suite.area(p)),
            win("code", 21, c, wide.first),
            win("term", 21, c, wide.second),
            win("pr", 22, c, wide.first),
            win("settings", 22, c, wide.second),
            // design-allow(size): Telegram floating over the centre's 2, where the mockup has it.
            win("chat", 22, c, ({ x: 100, y: 760, w: 800, h: 560 }), true),
            win("game", 23, c, suite.area(c)),
            win("files", 24, c, wide.first),
            win("nvim", 24, c, right.first),
            win("video", 24, c, right.second),
            win("cut", 31, c, suite.area(c)),
            win("music", 32, c, wide.first),
            win("notes", 32, c, wide.second)
        ];
        let ext2 = [21, 22, 23, 24, 25];
        if (full) {
            ext2 = [21, 22, 23, 24, 25, 26, 27, 28, 29, 30];
            for (let id = 25; id <= 30; id++)
                windows.push(win(`extra${id}`, id, c, suite.area(c)));
        }
        const spaces = [[1, "eDP-1"], [2, "eDP-1"], [3, "eDP-1"], [11, "DP-1"], [12, "DP-1"], [13, "DP-1"], [14, "DP-1"], ...ext2.map(id => [id, "DP-2"]), [31, "DP-2"], [32, "DP-2"], [33, "DP-2"]];
        return {
            screens: [p, c, l],
            workspaces: spaces.map(each => ({ id: each[0], screen: each[1] })),
            windows,
            shown: { "DP-1": 11, "DP-2": 21, "eDP-1": 1 },
            focused: "DP-2",
            names: { "3": "Studio" }
        };
    }

    function three(full) {
        return Model.deskOf(suite.threeInput(full), suite.m, null);
    }

    function keyOf(desk, id) {
        return Model.keyOfId(desk, id);
    }

    function views(desk, carry) {
        return Model.viewsOf(desk, carry ?? null, suite.m);
    }

    function middle(box) {
        return { x: box.x + box.w / 2, y: box.y + box.h / 2 };
    }

    // A point a third of the way from window `address`'s middle toward its `side`, in the world.
    function sidePoint(desk, all, address, side) {
        const window = desk.windows[address];
        const box = Model.worldBox(all, { kind: "space", space: window.space });
        const r = window.rect;
        const dx = side === "left" ? -1 : side === "right" ? 1 : 0;
        const dy = side === "top" ? -1 : side === "bottom" ? 1 : 0;
        return Qt.point(box.x + (r.x + r.w / 2 + dx * r.w / 3) * box.s, box.y + (r.y + r.h / 2 + dy * r.h / 3) * box.s);
    }

    function carryWindow(desk, address) {
        const key = desk.windows[address].space;
        return { kind: "window", id: address, from: key, fromIndex: Model.groupOfKey(desk, key).keys.indexOf(key), target: null };
    }

    function carrySpace(desk, id) {
        const key = suite.keyOf(desk, id);
        const group = Model.groupOfKey(desk, key);
        return { kind: "space", id: key, from: group.block, fromIndex: group.keys.indexOf(key), target: null };
    }

    // ── The desk ──

    function test_each_screen_holds_its_own_group_and_the_primary_the_groups_waiting() {
        const desk = suite.three();

        compare(Model.groupsOn(desk, "DP-2").map(g => g.block), [2, 3]);
        compare(Model.groupsOn(desk, "DP-1").map(g => g.block), [1]);
        compare(Model.groupsOn(desk, "eDP-1").map(g => g.block), [0]);
        compare(Model.groupOfBlock(desk, 3).waits, true);
        compare(Model.groupOfBlock(desk, 3).name, "Studio");
        compare(Model.groupOfBlock(desk, 2).waits, false);
    }

    function test_the_empty_workspace_a_group_keeps_after_its_last_is_its_slot() {
        const desk = suite.three();

        compare(Model.groupOfBlock(desk, 2).places, [21, 22, 23, 24]);
        compare(Model.groupOfBlock(desk, 1).places, [11, 12, 13]);
        compare(Model.groupOfBlock(desk, 3).places, [31, 32]);
    }

    function test_an_empty_workspace_shown_is_one_of_its_group() {
        const input = suite.threeInput();
        input.shown["DP-1"] = 14;

        compare(Model.groupOfBlock(Model.deskOf(input, suite.m, null), 1).places, [11, 12, 13, 14]);
    }

    function test_the_laptop_alone_holds_every_group_its_own_first() {
        const input = suite.threeInput();
        input.screens = [Object.assign({}, suite.laptop, { primary: true })];
        input.workspaces = input.workspaces.map(each => ({ id: each.id, screen: "eDP-1" }));
        const desk = Model.deskOf(input, suite.m, null);

        compare(Model.groupsOn(desk, "eDP-1").map(g => g.block), [0, 1, 2, 3]);
        compare(Model.groupsOn(desk, "eDP-1").map(g => g.waits), [false, true, true, true]);
    }

    function test_a_window_s_box_is_on_its_workspace_s_desktop() {
        const desk = suite.three();

        compare(desk.windows.game.rect, suite.area(suite.centre));
        compare(desk.windows.docs.rect, suite.halves(suite.area(suite.portrait)).first);
    }

    function test_a_workspace_keeps_its_key_when_its_windows_move_to_another_place() {
        const before = suite.three();
        const game = suite.keyOf(before, 23);
        const input = suite.threeInput();
        // The bar's carry put the game's windows on 21 and the editor's on 22, 23.
        input.windows = input.windows.map(w => w.space === 23 ? Object.assign({}, w, { space: 21 }) : w.space === 21 ? Object.assign({}, w, { space: 22 }) : w.space === 22 ? Object.assign({}, w, { space: 23 }) : w);
        const after = Model.deskOf(input, suite.m, before);

        compare(suite.keyOf(after, 21), game);
        compare(after.windows.game.space, game);
        compare(after.windows.code.space, suite.keyOf(before, 21));
    }

    function test_a_group_grows_into_the_id_after_its_last_else_the_lowest_free() {
        compare(Model.nextPlace(2, [21, 22, 23]), 24);
        compare(Model.nextPlace(0, [1, 2, 4, 5, 6, 7, 8, 9, 10]), 3);
        compare(Model.nextPlace(0, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]), 0);
    }

    // ── The grid ──

    function test_a_lone_workspace_is_drawn_no_larger_than_a_three_by_three_grid_would() {
        const s = suite.laptop;
        const layout = Model.arrange(s.width, s.height, [{ group: 0, items: ["a"], plus: true, waiting: false }], suite.m);
        const gutters = 2 * K.Tokens.space.s24;
        const aspect = (s.height - K.Tokens.size.bar) / s.width;
        const cap = Math.min((s.width - 2 * K.Tokens.space.s48 - gutters) / 3, (s.height - 2 * K.Tokens.space.s48 - gutters) / 3 / aspect);

        compare(layout.spaces.a.w, Math.floor(cap));
    }

    function test_a_waiting_group_is_drawn_at_half_the_size_under_a_name() {
        const s = suite.centre;
        const layout = Model.arrange(s.width, s.height, [{ group: 2, items: ["a", "b"], plus: true, waiting: false }, { group: 3, items: ["c"], plus: true, waiting: true }], suite.m);

        fuzzyCompare(layout.spaces.c.w, layout.spaces.a.w / 2, 1);
        compare(layout.sections[0].label, null);
        verify(layout.sections[1].label !== null);
        verify(layout.sections[1].label.y < layout.spaces.c.y);
    }

    function test_every_row_is_centred_on_the_screen() {
        const s = suite.centre;
        const layout = Model.arrange(s.width, s.height, [{ group: 2, items: ["a", "b", "c"], plus: true, waiting: false }], suite.m);
        const places = layout.sections[0].places;
        const first = places[0];
        const last = places[places.length - 1];

        fuzzyCompare(first.x, s.width - (last.x + last.w), 1);
    }

    function test_nine_windows_on_one_tile_small_and_ten_workspaces_leave_no_slot() {
        const desk = suite.three(true);
        const all = suite.views(desk);
        const section = Model.viewOf(all, "DP-2").layout.sections[0];

        compare(section.items.length, 10);
        compare(section.plus, null);
    }

    // ── Where a window would go ──

    function test_a_window_over_the_game_sits_in_its_left_or_right_half() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        const all = suite.views(desk, carry);
        const game = suite.keyOf(desk, 23);
        const halves = suite.halves(suite.area(suite.centre));

        for (const side of ["left", "right"]) {
            carry.target = Model.windowTarget(desk, all, suite.sidePoint(desk, all, "game", side), carry, suite.m);
            compare(carry.target, { kind: "space", space: game, at: { window: "game", side } });
            const tiles = Model.tilesShown(desk, game, carry, suite.m);
            compare(tiles.term, side === "left" ? halves.first : halves.second);
            compare(tiles.game, side === "left" ? halves.second : halves.first);
        }
    }

    function test_a_window_over_btop_on_the_portrait_sits_in_its_top_half() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "git");
        const all = suite.views(desk, carry);
        const btop = suite.keyOf(desk, 13);

        carry.target = Model.windowTarget(desk, all, suite.sidePoint(desk, all, "btop", "top"), carry, suite.m);

        compare(carry.target, { kind: "space", space: btop, at: { window: "btop", side: "top" } });
        compare(Model.tilesShown(desk, btop, carry, suite.m).git, suite.halves(suite.area(suite.portrait)).first);
    }

    function test_a_window_over_one_of_three_splits_that_one_and_the_rest_stay() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        const all = suite.views(desk, carry);
        const fourth = suite.keyOf(desk, 24);

        carry.target = Model.windowTarget(desk, all, suite.sidePoint(desk, all, "nvim", "left"), carry, suite.m);
        const tiles = Model.tilesShown(desk, fourth, carry, suite.m);

        compare(carry.target.at, { window: "nvim", side: "left" });
        compare(tiles.files, desk.windows.files.rect);
        compare(tiles.video, desk.windows.video.rect);
        compare(tiles.term, suite.halves(desk.windows.nvim.rect).first);
    }

    function test_lifted_a_tiled_window_leaves_its_room_to_its_neighbour() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");

        compare(Model.tilesShown(desk, suite.keyOf(desk, 21), carry, suite.m).code, suite.area(suite.centre));
        const fourth = Model.closeUp(Model.tiledOf(desk, suite.keyOf(desk, 24)), "files", K.Tokens.size.gap);
        compare(fourth.nvim.w, suite.area(suite.centre).w);
        compare(fourth.video.y, desk.windows.video.rect.y);
        const lower = Model.closeUp(Model.tiledOf(desk, suite.keyOf(desk, 24)), "nvim", K.Tokens.size.gap);
        compare(lower.video, suite.halves(suite.area(suite.centre)).second);
        compare(lower.files, desk.windows.files.rect);
    }

    function test_a_floating_window_takes_no_place_and_floats_where_it_is_let_go() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "chat");
        const all = suite.views(desk, carry);
        const game = suite.keyOf(desk, 23);

        carry.target = Model.windowTarget(desk, all, suite.middle(Model.worldBox(all, { kind: "space", space: game })), carry, suite.m);

        compare(carry.target, { kind: "space", space: game });
        compare(Model.tilesShown(desk, game, carry, suite.m).game, desk.windows.game.rect);
        // design-allow(size): a test's fixture, not a design value.
        const placed = { x: 300, y: 200, w: 800, h: 560 };
        compare(Model.callOf(desk, carry, placed, suite.m), { call: "window", address: "chat", id: 23, x: suite.centre.x + 300, y: suite.centre.y + suite.m.bar + 200 });
    }

    function test_a_window_over_an_empty_workspace_sits_in_the_whole() {
        const input = suite.threeInput();
        input.windows = input.windows.filter(w => w.address !== "game");
        input.shown["DP-2"] = 23;
        const desk = Model.deskOf(input, suite.m, null);
        const carry = suite.carryWindow(desk, "term");
        carry.target = { kind: "space", space: suite.keyOf(desk, 23) };

        compare(Model.tilesShown(desk, suite.keyOf(desk, 23), carry, suite.m).term, suite.area(suite.centre));
    }

    function test_between_two_workspaces_a_window_makes_a_new_one_there() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        const all = suite.views(desk, carry);
        const section = Model.viewOf(all, "DP-2").layout.sections[0];
        const third = section.places[2];
        const gutter = { x: suite.centre.x + third.x - K.Tokens.space.s24 / 2, y: suite.centre.y + third.y + third.h / 2 };

        carry.target = Model.windowTarget(desk, all, gutter, carry, suite.m);

        compare(carry.target, { kind: "between", group: 2, index: 2 });
        compare(Model.callOf(desk, carry, null, suite.m), { call: "windowBetween", address: "term", block: 2, index: 3 });
    }

    function test_a_window_on_another_screen_s_slot_goes_after_that_group_s_last() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        const all = suite.views(desk, carry);

        carry.target = Model.windowTarget(desk, all, suite.middle(Model.worldBox(all, { kind: "plus", group: 0 })), carry, suite.m);

        compare(carry.target, { kind: "plus", group: 0 });
        compare(Model.callOf(desk, carry, null, suite.m), { call: "windowAfter", address: "term", block: 0 });
        compare(Model.tilesShown(desk, suite.keyOf(desk, 21), carry, suite.m).term, undefined);
    }

    function test_a_window_over_another_screen_s_workspace_goes_to_its_id() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        const all = suite.views(desk, carry);

        carry.target = Model.windowTarget(desk, all, suite.sidePoint(desk, all, "discord", "bottom"), carry, suite.m);

        compare(Model.callOf(desk, carry, null, suite.m), { call: "window", address: "term", id: 12, beside: "discord", side: "bottom" });
    }

    function test_a_full_group_refuses_a_new_workspace() {
        const desk = suite.three(true);
        const carry = suite.carryWindow(desk, "mail");
        const all = suite.views(desk, carry);
        const section = Model.viewOf(all, "DP-2").layout.sections[0];
        const second = section.places[1];

        carry.target = Model.windowTarget(desk, all, { x: suite.centre.x + second.x - K.Tokens.space.s24 / 2, y: suite.centre.y + second.y + second.h / 2 }, carry, suite.m);

        compare(carry.target, { kind: "refused", group: 2 });
        compare(Model.callOf(desk, carry, null, suite.m), null);
    }

    function test_a_window_let_go_where_it_was_asks_nothing() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        carry.target = { kind: "space", space: suite.keyOf(desk, 21) };

        compare(Model.callOf(desk, carry, null, suite.m), null);
        carry.target = { kind: "space", space: suite.keyOf(desk, 21), at: { window: "code", side: "left" } };
        compare(Model.callOf(desk, carry, null, suite.m), { call: "window", address: "term", id: 21, beside: "code", side: "left" });
    }

    // ── Where a workspace would go ──

    function test_a_workspace_in_a_place_s_zone_proposes_that_place() {
        const desk = suite.three();
        const carry = suite.carrySpace(desk, 24);
        const zones = Model.zonesOf(desk, carry, suite.m);
        const all = suite.views(desk, carry);
        const section = Model.viewOf(all, "DP-2").layout.sections[0];

        carry.target = Model.spaceTarget(desk, all, Qt.point(suite.centre.x + section.places[1].x + section.places[1].w / 2, suite.centre.y + section.places[1].y + section.places[1].h / 2), carry, zones, suite.m);

        compare(carry.target, { kind: "between", group: 2, index: 1 });
        compare(Model.callOf(desk, carry, null, suite.m), { call: "carry", id: 24, block: 2, index: 2 });
    }

    function test_a_workspace_to_another_screen_opens_a_room_in_its_group() {
        const desk = suite.three();
        const carry = suite.carrySpace(desk, 24);
        const zones = Model.zonesOf(desk, carry, suite.m);
        const all = suite.views(desk, carry);
        const place = Model.viewOf(all, "DP-1").layout.sections[0].places[1];

        carry.target = Model.spaceTarget(desk, all, Qt.point(place.x + place.w / 2, place.y + place.h / 2), carry, zones, suite.m);

        compare(carry.target, { kind: "between", group: 1, index: 1 });
        compare(Model.roomsNow(carry).length, 2);
        compare(Model.callOf(desk, carry, null, suite.m), { call: "carry", id: 24, block: 1, index: 2 });
    }

    function test_a_workspace_into_a_small_group_s_slot_goes_after_its_last() {
        const desk = suite.three();
        const carry = suite.carrySpace(desk, 24);
        const zones = Model.zonesOf(desk, carry, suite.m);
        const all = suite.views(desk, carry);

        carry.target = Model.spaceTarget(desk, all, suite.middle(Model.worldBox(all, { kind: "plus", group: 3 })), carry, zones, suite.m);

        compare(carry.target, { kind: "plus", group: 3 });
        compare(Model.callOf(desk, carry, null, suite.m), { call: "toGroup", id: 24, block: 3 });
    }

    function test_a_workspace_s_own_group_s_slot_takes_nothing() {
        const desk = suite.three();
        const carry = suite.carrySpace(desk, 24);
        const zones = Model.zonesOf(desk, carry, suite.m);
        const all = suite.views(desk, carry);

        compare(zones.filter(z => z.target.kind === "plus" && z.target.group === 2).length, 0);
        compare(Model.spaceTarget(desk, all, suite.middle(Model.worldBox(all, { kind: "plus", group: 2 })), carry, zones, suite.m), null);
    }

    function test_a_full_group_refuses_a_workspace_from_another() {
        const desk = suite.three(true);
        const carry = suite.carrySpace(desk, 1);
        const zones = Model.zonesOf(desk, carry, suite.m);
        const all = suite.views(desk, carry);

        carry.target = Model.spaceTarget(desk, all, suite.middle(Model.worldBox(all, { kind: "space", space: suite.keyOf(desk, 23) })), carry, zones, suite.m);

        compare(carry.target, { kind: "refused", group: 2 });
        compare(Model.callOf(desk, carry, null, suite.m), null);
    }

    function test_a_workspace_let_go_at_its_own_place_asks_nothing() {
        const desk = suite.three();
        const carry = suite.carrySpace(desk, 24);
        carry.target = { kind: "between", group: 2, index: 3 };

        compare(Model.callOf(desk, carry, null, suite.m), null);
    }

    // ── What letting go leaves ──

    function test_a_new_workspace_between_two_shifts_the_later_places_up() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        carry.target = { kind: "between", group: 2, index: 2 };
        const after = Model.applied(desk, carry, null, suite.m);
        const group = Model.groupOfBlock(after, 2);

        compare(group.places, [21, 22, 23, 24, 25]);
        compare(group.keys[3], suite.keyOf(desk, 23));
        compare(Model.idOf(after, after.windows.term.space), 23);
        compare(after.windows.code.rect, suite.area(suite.centre));
    }

    function test_a_tiled_window_let_go_on_the_game_tiles_in_the_half_it_was_shown_in() {
        const desk = suite.three();
        const game = suite.keyOf(desk, 23);
        const carry = suite.carryWindow(desk, "term");
        carry.target = { kind: "space", space: game, at: { window: "game", side: "right" } };
        const after = Model.applied(desk, carry, null, suite.m);
        const split = suite.halves(suite.area(suite.centre));

        compare(after.windows.term.space, game);
        compare(after.windows.term.rect, split.second);
        compare(after.windows.game.rect, split.first);
    }

    function test_a_tiled_window_on_a_new_workspace_takes_the_whole_room() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        carry.target = { kind: "plus", group: 0 };
        const after = Model.applied(desk, carry, null, suite.m);

        compare(after.windows.term.rect, suite.area(suite.laptop));
    }

    function test_the_pointer_stands_where_each_target_is_proposed() {
        const desk = suite.three();
        const all = suite.views(desk);
        const window = suite.carryWindow(desk, "term");
        // A workspace with no window but the carried one is proposed whole.
        const alone = suite.carryWindow(desk, "mail");
        const targets = [
            [window, { kind: "space", space: suite.keyOf(desk, 23), at: { window: "game", side: "left" } }],
            [alone, { kind: "space", space: suite.keyOf(desk, 1) }],
            [window, { kind: "between", group: 2, index: 2 }],
            [window, { kind: "plus", group: 0 }]
        ];
        for (const [carry, target] of targets)
            compare(JSON.stringify(Model.windowTarget(desk, all, Model.pointOf(desk, all, carry, target, suite.m, "DP-2"), carry, suite.m)), JSON.stringify(target));
        const space = suite.carrySpace(desk, 24);
        const zones = Model.zonesOf(desk, space, suite.m);
        const there = { kind: "between", group: 1, index: 1 };
        compare(JSON.stringify(Model.spaceTarget(desk, all, Model.pointOf(desk, all, space, there, suite.m, "DP-2"), space, zones, suite.m)), JSON.stringify(there));
        const bin = Model.pointOf(desk, all, window, { kind: "bin" }, suite.m, "DP-2");
        verify(Model.overBin(Model.viewOf(all, "DP-2"), bin, suite.m));
    }

    function test_a_press_finds_the_topmost_window_its_workspace_a_slot_or_the_wallpaper() {
        const desk = suite.three();
        const all = suite.views(desk);
        const pulls = suite.keyOf(desk, 22);

        compare(Model.hit(desk, all, Model.pointOf(desk, all, suite.carryWindow(desk, "term"), { kind: "space", space: suite.keyOf(desk, 23), at: { window: "game", side: "left" } }, suite.m), null, suite.m), { kind: "window", id: "game", space: suite.keyOf(desk, 23) });
        const chat = desk.windows.chat;
        const box = Model.worldBox(all, { kind: "space", space: pulls });
        compare(Model.hit(desk, all, Qt.point(box.x + (chat.rect.x + 2) * box.s, box.y + (chat.rect.y + 2) * box.s), null, suite.m), { kind: "window", id: "chat", space: pulls });
        compare(Model.hit(desk, all, suite.middle(Model.worldBox(all, { kind: "plus", group: 2 })), null, suite.m), { kind: "plus", group: 2 });
        compare(Model.hit(desk, all, Qt.point(suite.centre.x + 2, suite.centre.y + 2), null, suite.m), { kind: "wallpaper" });
    }

    function test_a_group_goes_by_its_name_else_its_number() {
        compare(Model.nameOf({ block: 3, name: "Studio" }), "Studio");
        compare(Model.nameOf({ block: 1, name: "" }), "Group 2");
    }

    function test_a_workspace_into_another_group_grows_that_one_and_closes_up_its_own() {
        const desk = suite.three();
        const carry = suite.carrySpace(desk, 22);
        carry.target = { kind: "plus", group: 3 };
        const after = Model.applied(desk, carry, null, suite.m);

        compare(Model.groupOfBlock(after, 3).places, [31, 32, 33]);
        compare(Model.groupOfBlock(after, 2).places, [21, 22, 23]);
        compare(Model.idOf(after, suite.keyOf(desk, 22)), 33);
        compare(Model.idOf(after, suite.keyOf(desk, 24)), 23);
    }

    // ── The delete slot ──

    function test_the_delete_slot_s_reach_is_round_its_corner_of_one_screen() {
        const desk = suite.three();
        const all = suite.views(desk);
        const view = Model.viewOf(all, "DP-2");
        const slot = Model.slotBox(view, null, suite.m);

        verify(Model.overBin(view, suite.middle(slot), suite.m));
        verify(Model.overBin(view, Qt.point(slot.x - K.Tokens.scale.drop_reach * suite.centre.height + slot.w / 2 + 1, slot.y + slot.h / 2), suite.m));
        verify(!Model.overBin(view, suite.middle(Model.worldBox(all, { kind: "space", space: suite.keyOf(desk, 21) })), suite.m));
        verify(!Model.overBin(view, Qt.point(suite.laptop.x + 10, suite.laptop.y + suite.laptop.height - 10), suite.m));
        compare(slot.h, K.Tokens.size.drop_slot + 2 * K.Tokens.space.s16);
        compare(slot.x + slot.w, suite.centre.x + suite.centre.width - K.Tokens.space.s48);
    }

    function test_a_thing_in_the_slot_fits_its_room_keeping_its_shape() {
        const slot = { x: 0, y: 0, w: 2 * K.Tokens.space.s16 + 2 * K.Tokens.size.drop_slot, h: 2 * K.Tokens.space.s16 + K.Tokens.size.drop_slot };
        const held = Model.inSlot(slot, { w: 400, h: 200 }, suite.m);

        compare(held.k, K.Tokens.size.drop_slot / 200);
        compare(held.x, K.Tokens.space.s16);
    }

    // Where each window is now, as Hyprland says: `desk`'s workspaces' ids.
    function where(desk) {
        const result = {};
        for (const address of Object.keys(desk.windows))
            result[address] = Model.idOf(desk, desk.windows[address].space);
        return result;
    }

    function test_a_window_taken_waits_gives_its_room_on_and_closes_when_its_time_is_up() {
        const desk = suite.three();
        const code = suite.keyOf(desk, 21);
        const result = Model.take(desk, { window: "term" }, suite.m);

        compare(result.desk.spaces[code].windows, ["code"]);
        compare(desk.spaces[code].windows, ["code", "term"]);
        compare(result.desk.windows.code.rect, suite.area(suite.centre));
        compare(result.desk.spaces[code].focused, "code");
        compare(Model.deleteCall(result.taken, suite.where(desk)), { call: "close", addresses: ["term"] });
        compare(Model.deleteCall(result.taken, {}), null);
    }

    function test_a_workspace_waiting_leaves_every_other_id_as_hyprland_has_it() {
        const desk = suite.three();
        const game = suite.keyOf(desk, 23);
        const files = suite.keyOf(desk, 24);
        const result = Model.take(desk, { space: game }, suite.m);

        compare(Model.groupOfBlock(result.desk, 2).places, [21, 22, 24]);
        compare(Model.idOf(result.desk, files), 24);
        compare(Model.deleteCall(result.taken, suite.where(desk)), { call: "delete", id: 23, screen: "DP-2" });
        compare(Model.groupOfBlock(Model.settled(result.desk, result.taken), 2).places, [21, 22, 23]);
    }

    function test_a_waiting_workspace_is_deleted_where_its_windows_are_now() {
        const desk = suite.three();
        const result = Model.take(desk, { space: suite.keyOf(desk, 24) }, suite.m);
        const where = suite.where(desk);
        // Its windows shifted onto 23 meanwhile, and the game onto 24.
        where.files = 23;
        where.nvim = 23;
        where.video = 23;
        where.game = 24;

        compare(Model.deleteCall(result.taken, where), { call: "delete", id: 23, screen: "DP-2" });
        // A window of another workspace come onto its id: its own windows close alone.
        where.code = 23;
        compare(Model.deleteCall(result.taken, where), { call: "close", addresses: ["files", "nvim", "video"] });
    }

    function test_an_empty_waiting_workspace_is_deleted_only_while_it_stays_empty() {
        const input = suite.threeInput();
        input.windows = input.windows.filter(w => w.address !== "game");
        input.shown["DP-2"] = 23;
        const desk = Model.deskOf(input, suite.m, null);
        const result = Model.take(desk, { space: suite.keyOf(desk, 23) }, suite.m);
        const where = suite.where(desk);

        compare(result.desk.shown["DP-2"], suite.keyOf(desk, 21));
        compare(Model.deleteCall(result.taken, where), { call: "delete", id: 23, screen: "DP-2" });
        where.term = 23;
        compare(Model.deleteCall(result.taken, where), null);
    }

    function test_taking_a_thing_back_out_puts_back_only_it() {
        const desk = suite.three();
        const term = Model.take(desk, { window: "term" }, suite.m);
        // A workspace carried meanwhile stays carried.
        const carry = suite.carrySpace(term.desk, 24);
        carry.target = { kind: "between", group: 2, index: 0 };
        const moved = Model.applied(term.desk, carry, null, suite.m);
        const back = Model.restore(moved, term.taken);

        compare(Model.groupOfBlock(back, 2).keys[0], suite.keyOf(desk, 24));
        compare(back.spaces[suite.keyOf(desk, 21)].windows, ["code", "term"]);
        compare(back.windows.code.rect, desk.windows.code.rect);
        compare(back.windows.term.rect, desk.windows.term.rect);

        const game = Model.take(desk, { space: suite.keyOf(desk, 23) }, suite.m);
        const again = Model.restore(game.desk, game.taken);
        compare(Model.groupOfBlock(again, 2).keys, Model.groupOfBlock(desk, 2).keys);
        compare(Model.groupOfBlock(again, 2).places, Model.groupOfBlock(desk, 2).places);
    }

    function test_a_tiled_window_let_go_in_the_half_it_has_asks_nothing() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        carry.target = { kind: "space", space: suite.keyOf(desk, 21), at: { window: "code", side: "right" } };

        compare(Model.callOf(desk, carry, null, suite.m), null);
    }

    function test_a_floating_window_let_go_on_its_own_workspace_floats_there() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "chat");
        carry.target = { kind: "space", space: suite.keyOf(desk, 22) };
        const r = desk.windows.chat.rect;

        compare(Model.callOf(desk, carry, r, suite.m), null);
        // design-allow(size): a test's fixture, not a design value.
        compare(Model.callOf(desk, carry, { x: r.x + 40, y: r.y, w: r.w, h: r.h }, suite.m), { call: "window", address: "chat", id: 22, x: suite.centre.x + r.x + 40, y: suite.centre.y + suite.m.bar + r.y });
    }

    function test_a_window_sent_by_the_keys_takes_a_half_of_the_focused_one() {
        const desk = suite.three();
        const carry = suite.carryWindow(desk, "term");
        const pr = suite.keyOf(desk, 22);
        carry.target = { kind: "space", space: pr };
        const shown = Model.tilesShown(desk, pr, carry, suite.m);
        const room = desk.windows.pr.rect;

        verify(shown.term.w < suite.area(suite.centre).w);
        compare(shown.term.x + shown.term.w, room.x + room.w);
        compare(shown.pr.x, room.x);
    }

    function test_a_screens_own_group_stands_over_the_ones_waiting_there() {
        const input = suite.threeInput();
        input.screens = input.screens.filter(screen => screen.name === "DP-2");
        for (const space of input.workspaces)
            space.screen = "DP-2";
        const desk = Model.deskOf(input, suite.m, null);

        compare(Model.groupsOn(desk, "DP-2").map(group => group.block), [2, 0, 1, 3]);
    }

    function test_dwindle_gives_a_window_s_room_to_its_sibling_in_a_two_by_two() {
        // Wide: cut left from right first, then each side top from bottom.
        const rects = {
            a: { x: 0, y: 0, w: 100, h: 50 },
            b: { x: 0, y: 60, w: 100, h: 50 },
            c: { x: 110, y: 0, w: 100, h: 50 },
            d: { x: 110, y: 60, w: 100, h: 50 }
        };

        compare(Model.siblingsOf(rects, Object.assign({ key: "a" }, rects.a), 10), ["b"]);
        // design-allow(size): a test's fixture, not a design value.
        compare(Model.closeUp(rects, "a", 10).b, { x: 0, y: 0, w: 100, h: 110 });
        // Three: one left, two stacked right; the left one's room goes to both.
        const three = { a: rects.a, c: rects.c, d: rects.d };
        // design-allow(size): a test's fixture, not a design value.
        three.a = { x: 0, y: 0, w: 100, h: 110 };
        compare(Model.siblingsOf(three, Object.assign({ key: "a" }, three.a), 10), ["c", "d"]);
    }

    // ── The keyboard ──

    function test_the_arrows_go_to_the_next_workspace_that_way_across_screens() {
        const desk = suite.three();
        const all = suite.views(desk);
        const first = suite.keyOf(desk, 21);

        compare(Model.neighbour(all, first, "right"), suite.keyOf(desk, 22));
        compare(Model.groupOfKey(desk, Model.neighbour(all, first, "left")).block, 1);
        compare(Model.screenOfKey(desk, Model.neighbour(all, suite.keyOf(desk, 1), "left")).name, "DP-2");
    }

    function test_the_miniatures_arrive_by_how_far_they_stand_from_the_shown_one() {
        const desk = suite.three();

        compare(Model.rankOf(desk, suite.keyOf(desk, 21)), 0);
        compare(Model.rankOf(desk, suite.keyOf(desk, 22)), 1);
        compare(Model.rankOf(desk, suite.keyOf(desk, 24)), 3);
        compare(Model.rankOf(desk, suite.keyOf(desk, 31)), 3);
    }

    function test_where_a_thing_is_taken_is_a_share_held_within_it() {
        compare(Model.shareOf(suite.m.windowGap, 4 * suite.m.windowGap), 0.25);
        compare(Model.shareOf(-suite.m.windowGap, suite.m.windowGap), 0);
        compare(Model.shareOf(2 * suite.m.windowGap, suite.m.windowGap), 1);
        compare(Model.shareOf(suite.m.windowGap, 0), 0);
    }
}
