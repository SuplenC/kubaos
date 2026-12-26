import QtQuick
import QtTest
import KubaOS.Components as K

// Glass that blurs what is behind it in its own window hides that sharp picture under it: it sees
// only the blur.
TestCase {
    id: suite

    name: "Glass"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 240
    // design-allow(size): a test's fixture, not a design value.
    height: 120
    visible: true

    // A page of sharp dark bars on nothing, as a card's words lie on its own glass.
    component Bars: Item {
        Repeater {
            // design-allow(size): a test's fixture, not a design value.
            model: 24

            Rectangle {
                required property int index

                // design-allow(size): a test's fixture, not a design value.
                x: index * 10
                // design-allow(size): a test's fixture, not a design value.
                width: 2
                height: parent.height
                color: K.Tokens.color.on_surface
            }
        }
    }

    Item {
        id: scene

        width: suite.width
        height: suite.height

        // What the window shows under the page, as the compositor shows the desktop: the bars stand
        // out from it.
        Rectangle {
            anchors.fill: parent
            color: K.Tokens.color.surface
        }

        Bars {
            id: page

            anchors.fill: parent
        }

        K.Glass {
            id: glass

            anchors.fill: parent
            behind: page
        }
    }

    // How far apart the lightest and the darkest pixel of the middle row are, inside the glass's
    // edges, 0 to 1.
    function spread(): real {
        const image = grabImage(scene);
        const y = Math.round(scene.height / 2);
        let least = 1;
        let most = 0;
        // design-allow(size): a test's fixture, not a design value.
        for (let x = 40; x < scene.width - 40; x++) {
            const pixel = image.pixel(x, y);
            const light = (pixel.r + pixel.g + pixel.b) / 3;
            least = Math.min(least, light);
            most = Math.max(most, light);
        }
        return most - least;
    }

    function init(): void {
        glass.behind = page;
        glass.under = K.Tokens.color.surface;
        wait(100);
    }

    function test_given_what_is_behind_it_the_glass_shows_none_of_it_sharp(): void {
        const seen = spread();

        glass.under = "transparent";
        wait(100);
        const bare = spread();

        verify(bare > 0.08, `with nothing under it the bars show sharp, ${bare}, so the measure can see them`);
        verify(seen < bare / 4, `the bars show through at ${seen}, against ${bare} with nothing under the glass`);
    }

    function test_with_nothing_behind_it_the_glass_lays_nothing_under_itself(): void {
        glass.behind = null;
        wait(100);

        verify(spread() > 0.08, "what lies under is the compositor's to blur");
    }
}
