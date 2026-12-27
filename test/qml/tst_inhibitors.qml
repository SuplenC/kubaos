import QtQuick
import QtTest
import "../../config/quickshell/services/inhibitors.js" as Inhibitors

// What logind's inhibitor locks say: busctl's JSON answer read into locks, and of those the apps
// that block a shut down, one per app with every process of it that holds one. Whether logind
// answered at all is told apart from an answer of none.
TestCase {
    name: "Inhibitors"

    function answer(locks) {
        return JSON.stringify({
            type: "a(ssssuu)",
            data: [locks]
        });
    }

    function test_parse() {
        const locks = Inhibitors.parse(answer([["shutdown:sleep", "Zed", "2 files unsaved", "block", 1000, 4102], ["sleep", "NetworkManager", "Sleep lock", "delay", 0, 812]]));
        compare(locks.length, 2);
        compare(locks[0].what, ["shutdown", "sleep"]);
        compare(locks[0].who, "Zed");
        compare(locks[0].why, "2 files unsaved");
        compare(locks[0].mode, "block");
        compare(locks[0].uid, 1000);
        compare(locks[0].pid, 4102);
        compare(locks[1].what, ["sleep"]);
    }

    function test_unreadable_data() {
        return [
            {
                tag: "not JSON",
                text: "Failed to connect to bus"
            },
            {
                tag: "empty",
                text: ""
            },
            {
                tag: "no data",
                text: "{}"
            },
            {
                tag: "short lock",
                text: answer([["shutdown", "Zed"]])
            }
        ];
    }

    function test_unreadable(data) {
        compare(Inhibitors.parse(data.text), []);
    }

    function test_blocking() {
        const locks = Inhibitors.parse(answer([["shutdown", "Zed", "unsaved", "block", 1000, 4102], ["sleep", "Files", "copying", "block", 1000, 4101], ["shutdown", "NetworkManager", "", "delay", 0, 812], ["shutdown:idle", "Zed", "again", "block", 1000, 4102], ["handle-power-key:shutdown", "Files", "copying", "block", 1000, 4101]]));
        const blocking = Inhibitors.blocking(locks);
        compare(blocking.map(each => each.who), ["Zed", "Files"]);
        compare(blocking[0].why, "unsaved");
    }

    function test_every_process_of_an_app_is_kept() {
        const locks = Inhibitors.parse(answer([["shutdown", "Editor", "unsaved", "block", 1000, 4102], ["shutdown", "Editor", "also unsaved", "block", 1000, 4110], ["shutdown", "constructor", "a name like an object's", "block", 1000, 4120]]));
        const blocking = Inhibitors.blocking(locks);
        compare(blocking.map(each => each.who), ["Editor", "constructor"]);
        compare(blocking[0].pids, [4102, 4110]);
        compare(blocking[0].why, "unsaved");
    }

    function test_answered() {
        verify(Inhibitors.answered(answer([])), "an answer of no locks is an answer");
        verify(!Inhibitors.answered(""), "a failed call answers nothing");
        verify(!Inhibitors.answered("{\"type\": \"s\"}"));
    }
}
