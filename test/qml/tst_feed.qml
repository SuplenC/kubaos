import QtQuick
import QtTest
import "../../config/quickshell/modules/notifications/feed.js" as Feed

// What the notifications panel, the bell and its peek show of the history: stacks by app, New and
// Earlier, the three most recent unread for the peek, and whether the bell shows at all.
TestCase {
    id: suite

    name: "Feed"

    // Newest first, as `Notifs.history` is.
    function note(id, app) {
        return {
            id: id,
            appName: app
        };
    }

    function unreadOf(ids) {
        return n => ids.includes(n.id);
    }

    function idsOf(stack) {
        return stack.items.map(n => n.id);
    }

    function test_several_from_one_app_stack_into_one_with_the_newest_first() {
        const history = [note(5, "Slack"), note(4, "Mail"), note(3, "Slack"), note(2, "Slack")];

        const stacks = Feed.stacks(history);

        compare(stacks.length, 2);
        compare(stacks[0].app, "Slack");
        compare(idsOf(stacks[0]), [5, 3, 2]);
        compare(idsOf(stacks[1]), [4]);
    }

    function test_a_stack_takes_the_place_of_its_newest() {
        const history = [note(3, "Mail"), note(2, "Slack"), note(1, "Mail")];

        compare(Feed.stacks(history).map(s => s.app), ["Mail", "Slack"]);
    }

    function test_an_app_without_a_name_stacks_by_its_desktop_entry() {
        const history = [
            {
                id: 2,
                appName: "",
                desktopEntry: "org.gnome.Nautilus"
            },
            {
                id: 1,
                appName: "",
                desktopEntry: "org.gnome.Nautilus"
            }
        ];

        compare(Feed.stacks(history).length, 1);
    }

    function test_unread_ones_are_new_and_the_rest_earlier() {
        const history = [note(4, "Slack"), note(3, "Mail"), note(2, "Slack"), note(1, "Mail")];

        const sections = Feed.sections(history, unreadOf([4, 2]));

        compare(sections.fresh.map(idsOf), [[4, 2]]);
        compare(sections.earlier.map(idsOf), [[3, 1]]);
    }

    function test_the_peek_s_footer_marks_all_read_worded_apart_from_a_card_s_mark_read() {
        compare(Feed.MARK_ALL, "Mark all read");
    }

    function test_the_peek_shows_the_three_most_recent_unread() {
        const history = [note(6, "A"), note(5, "B"), note(4, "C"), note(3, "D"), note(2, "E"), note(1, "F")];

        const peek = Feed.peek(history, unreadOf([6, 5, 4, 3, 1]));

        compare(peek.stacks.map(idsOf), [[6], [5], [4]]);
        compare(peek.more, 2);
    }

    function test_the_peek_leaves_out_what_is_read() {
        const history = [note(3, "A"), note(2, "B"), note(1, "C")];

        const peek = Feed.peek(history, unreadOf([3, 1]));

        compare(peek.stacks.map(idsOf), [[3], [1]]);
        compare(peek.more, 0);
    }

    function test_the_peek_stacks_by_app_so_a_burst_is_one_card() {
        const history = [note(5, "Slack"), note(4, "Slack"), note(3, "Mail"), note(2, "Slack"), note(1, "Slack")];

        const peek = Feed.peek(history, unreadOf([5, 4, 3, 2, 1]));

        compare(peek.stacks.map(idsOf), [[5, 4, 2, 1], [3]]);
        compare(peek.more, 0);
    }

    function test_more_counts_the_unread_past_the_three_cards() {
        const history = [note(6, "A"), note(5, "A"), note(4, "B"), note(3, "C"), note(2, "D"), note(1, "D")];

        const peek = Feed.peek(history, unreadOf([6, 5, 4, 3, 2, 1]));

        compare(peek.stacks.length, 3);
        compare(peek.more, 2, "D's two are past the three cards");
    }

    function test_with_nothing_unread_there_is_no_peek() {
        const peek = Feed.peek([note(1, "A")], unreadOf([]));

        compare(peek.stacks.length, 0);
        compare(peek.more, 0);
    }

    function test_the_bell_shows_only_while_there_are_notifications() {
        verify(!Feed.bellShown(0, false));
        verify(Feed.bellShown(1, false));
    }

    function test_while_do_not_disturb_is_on_the_bell_shows_with_none() {
        verify(Feed.bellShown(0, false, true), "crossed out, so it's clear why things are quiet");
        verify(!Feed.bellShown(0, false, false));
    }

    function test_with_always_show_the_bell_it_shows_with_none() {
        verify(Feed.bellShown(0, true));
        verify(Feed.bellShown(3, true));
    }

    function test_rows_list_the_sections_with_a_label_each() {
        const sections = Feed.sections([note(2, "A"), note(1, "B")], unreadOf([2]));

        const rows = Feed.rows(sections);

        compare(rows.map(r => r.kind), ["label", "card", "label", "card"]);
        compare(rows[0].text, "New");
        compare(rows[2].text, "Earlier");
    }

    function test_rows_leave_out_an_empty_section() {
        const rows = Feed.rows(Feed.sections([note(1, "A")], unreadOf([])));

        compare(rows.map(r => r.kind), ["label", "card"]);
        compare(rows[0].text, "Earlier");
    }

    function test_a_group_is_one_row_holding_its_notifications_newest_first() {
        const sections = Feed.sections([note(3, "A"), note(2, "A"), note(1, "B")], unreadOf([3, 2, 1]));

        const rows = Feed.rows(sections);

        compare(rows.length, 3);
        compare(rows[1].items.map(n => n.id), [3, 2]);
        verify(rows[1].stacked);
        verify(!rows[2].stacked);
    }

    function test_a_group_keeps_its_key_as_notifications_come() {
        const before = Feed.rows(Feed.sections([note(2, "A"), note(1, "A")], unreadOf([2, 1])));

        const after = Feed.rows(Feed.sections([note(3, "A"), note(2, "A"), note(1, "A")], unreadOf([3, 2, 1])));

        compare(after[1].key, before[1].key);
    }

    function test_a_row_the_preview_covers_any_of_fades_out_whole() {
        compare(Feed.behind(100, 200, 0, 150, 1, 0.6), 0, "under the preview's lower part");
        compare(Feed.behind(100, 200, 120, 180, 1, 0.6), 0, "the preview inside it");
    }

    function test_a_row_clear_of_the_preview_only_sits_back() {
        compare(Feed.behind(200, 300, 0, 150, 1, 0.6), 1 - 0.6);
        compare(Feed.behind(0, 50, 60, 200, 1, 0.6), 1 - 0.6, "above it");
    }

    function test_a_row_just_touching_the_preview_isn_t_covered() {
        compare(Feed.behind(150, 250, 0, 150, 1, 0.6), 1 - 0.6);
    }

    function test_rows_come_back_as_the_preview_tucks_in() {
        compare(Feed.behind(100, 200, 0, 150, 0, 0.6), 1);
        compare(Feed.behind(100, 200, 0, 150, 0.5, 0.6), 0.5);
    }

    function test_the_popups_group_by_app_keyed_by_it() {
        const groups = Feed.groups([note(4, "A"), note(3, "B"), note(2, "A")]);

        compare(groups.map(g => g.key), ["A", "B"]);
        compare(groups[0].items.map(n => n.id), [4, 2]);
    }

    function test_a_critical_popup_stands_alone_in_its_place() {
        const groups = Feed.groups([note(4, "A"), note(3, "A"), note(2, "A")], n => n.id === 3);

        compare(groups.map(g => g.key), ["A", "!3"]);
        compare(groups[0].items.map(n => n.id), [4, 2]);
        verify(groups[1].critical);
    }

    function test_plain_words_keep_a_unit_on_its_number_s_line() {
        compare(Feed.plain("<b>Done</b> in 41 s &amp; more"), "Done in 41\u00a0s & more");
    }

    function test_the_status_line_says_how_many_are_new() {
        compare(Feed.status(2, 5, ""), "2 new");
        compare(Feed.status(0, 5, ""), "All read");
        compare(Feed.status(0, 0, ""), "Silence is golden", "a line even when empty");
    }

    function test_the_status_line_is_never_empty() {
        for (const [unread, count, reason] of [[0, 0, ""], [0, 5, ""], [2, 5, ""], [0, 0, "manual"], [0, 0, "sharing"], [2, 5, "fullscreen"]])
            verify(Feed.status(unread, count, reason) !== "", `${unread} new of ${count}, ${reason || "not silenced"}`);
    }

    function test_the_status_line_says_why_it_is_silenced() {
        compare(Feed.status(2, 5, "sharing"), "Silenced while you share your screen");
        compare(Feed.status(2, 5, "fullscreen"), "Silenced while a window is fullscreen");
        compare(Feed.status(2, 5, "manual"), "Silenced until you turn it off");
        compare(Feed.status(2, 5, "overridden"), "2 new", "turned off during a share, it isn't silenced");
    }

    function test_the_do_not_disturb_tooltip_says_why_it_is_on() {
        compare(Feed.dndTip("sharing", true).body, "While you share your screen");
        compare(Feed.dndTip("fullscreen", false).body, "While a window is fullscreen");
        compare(Feed.dndTip("manual", false).body, "Until you turn it off");
        compare(Feed.dndTip("sharing", true).title, "Do not disturb is on");
    }

    function test_turned_off_during_one_the_tooltip_says_for_which() {
        compare(Feed.dndTip("overridden", true).body, "Off for this share");
        compare(Feed.dndTip("overridden", false).body, "Off while this window is fullscreen");
        compare(Feed.dndTip("overridden", true).title, "Do not disturb");
    }

    function test_off_the_tooltip_says_when_it_turns_on_by_itself() {
        const tip = Feed.dndTip("", false);

        compare(tip.title, "Do not disturb");
        verify(tip.body.includes("share your screen"));
    }

    function test_the_same_app_stacks_apart_in_new_and_earlier() {
        const rows = Feed.rows(Feed.sections([note(2, "A"), note(1, "A")], unreadOf([2])));

        compare(rows.filter(r => r.kind === "card").length, 2);
        verify(rows[1].key !== rows[3].key);
    }

    function action(identifier, text) {
        return {
            identifier: identifier,
            text: text
        };
    }

    function test_the_default_action_is_the_main_one_and_the_rest_follow_it() {
        const list = [action("reply", "Reply"), action("default", "View"), action("mute", "Mute")];

        const buttons = Feed.actions(list);

        compare(buttons.main.identifier, "default");
        compare(buttons.label, "View");
        compare(buttons.others.map(a => a.text), ["Reply", "Mute"]);
    }

    function test_with_no_default_action_the_first_is_the_main_one() {
        const buttons = Feed.actions([action("open", "Open"), action("eject", "Eject")]);

        compare(buttons.main.identifier, "open");
        compare(buttons.others.map(a => a.text), ["Eject"]);
    }

    function test_a_default_action_without_a_name_is_called_open() {
        compare(Feed.actions([action("default", "")]).label, "Open");
        compare(Feed.actions([action("default", "default")]).label, "Open");
    }

    function test_an_action_saying_what_the_main_one_says_is_left_out() {
        const list = [action("default", "Open"), action("open", "Open"), action("eject", "Eject")];

        compare(Feed.actions(list).others.map(a => a.identifier), ["eject"]);
    }

    function test_a_notification_without_actions_has_no_main_one() {
        const buttons = Feed.actions([]);

        compare(buttons.main, null);
        compare(buttons.label, "");
        compare(buttons.others, []);
    }
}
