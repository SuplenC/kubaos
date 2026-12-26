import QtQuick
import QtTest
import "../../config/quickshell/modules/lock/depth.js" as Depth

TestCase {
    name: "LockDepth"

    readonly property var on: Depth.settings("")
    readonly property var made: Depth.sidecar("format = 1\nmethod = \"sky\"\n[clock]\ntint = \"#aabbcc\"\n")

    function test_a_shipped_wallpaper_keeps_its_depth_files_in_a_folder_beside_it() {
        compare(Depth.folderOf("/sets/japanese/tokyo-tower.jpg", true, "/cache/abc"), "/sets/japanese/tokyo-tower.depth");
    }

    function test_a_picture_of_your_own_keeps_them_in_its_cache_folder() {
        compare(Depth.folderOf("/home/k/Pictures/wallpapers/harbour.jpg", false, "/cache/abc"), "/cache/abc");
    }

    function test_a_shipped_wallpaper_is_drawn_with_its_cutout_and_its_plate() {
        compare(Depth.layers("/sets/a/b.jpg", true, "/sets/a/b.depth", on, made), {
            cutout: "/sets/a/b.depth/cutout.png",
            plate: "/sets/a/b.depth/plate.png"
        });
    }

    function test_a_picture_of_your_own_has_a_cutout_and_no_plate() {
        compare(Depth.layers("/p/b.jpg", false, "/cache/abc", on, made), {
            cutout: "/cache/abc/cutout.png",
            plate: ""
        });
    }

    function test_depth_turned_off_keeps_the_shipped_depth_and_drops_your_own() {
        const off = Depth.settings("enabled = false\n");

        compare(Depth.layers("/sets/a/b.jpg", true, "/sets/a/b.depth", off, made).cutout, "/sets/a/b.depth/cutout.png");
        compare(Depth.layers("/p/b.jpg", false, "/cache/abc", off, made).cutout, "");
    }

    function test_a_skipped_picture_is_flat_whoever_made_its_depth() {
        const skipping = Depth.settings("skip = [\"/sets/a/b.jpg\"]\n");

        compare(Depth.layers("/sets/a/b.jpg", true, "/sets/a/b.depth", skipping, made), {
            cutout: "",
            plate: ""
        });
    }

    function test_a_picture_whose_depth_kept_no_cutout_is_flat() {
        const none = Depth.sidecar("format = 1\nmethod = \"none\"\n");

        compare(Depth.layers("/sets/a/b.jpg", true, "/sets/a/b.depth", on, none).cutout, "");
    }

    function test_a_skipped_path_with_a_comma_brackets_or_a_hash_is_read_whole() {
        const skipping = Depth.settings("skip = [\n  \"/p/tokyo, night.jpg\",\n  \"/p/tokyo [4k].jpg\",\n  \"/p/city #2.jpg\", # the third\n  'C:/literal, too.jpg',\n  \"/p/after.jpg\",\n]\npush = 0.02\n");

        compare(skipping.skip, ["/p/tokyo, night.jpg", "/p/tokyo [4k].jpg", "/p/city #2.jpg", "C:/literal, too.jpg", "/p/after.jpg"]);
        compare(skipping.push, 0.02);
    }

    function test_a_skip_list_on_one_line_keeps_its_quotes_and_its_comment_apart() {
        const skipping = Depth.settings("skip = [\"/p/a \\\"b\\\" #1.jpg\", \"/p/c].jpg\"] # skipped\n");

        compare(skipping.skip, ["/p/a \"b\" #1.jpg", "/p/c].jpg"]);
    }

    function test_a_tint_is_not_taken_for_a_comment() {
        compare(made.tint, "#aabbcc");
    }

    function test_an_asked_depth_waits_until_the_settings_say_it_or_its_command_is_over() {
        const asked = {
            "/p/a.jpg": false,
            "/p/b.jpg": true
        };

        // Off asked for a, on for b: the settings skip neither, then both.
        compare(Depth.stillAsked(asked, [], ""), {
            "/p/a.jpg": false
        });
        compare(Depth.stillAsked(asked, ["/p/a.jpg", "/p/b.jpg"], ""), {
            "/p/b.jpg": true
        });
        compare(Depth.stillAsked(asked, ["/p/a.jpg"], ""), {});
        compare(Depth.stillAsked(asked, ["/p/b.jpg"], "/p/a.jpg"), {
            "/p/b.jpg": true
        }, "a path whose command is over waits no longer, whatever the settings say");
    }
}
