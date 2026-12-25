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
}
