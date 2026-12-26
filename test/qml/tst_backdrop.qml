import QtQuick
import QtTest
import KubaOS.Components as K

// A backdrop centres its one thing, drops the parts that give way where the screen is short and
// takes them back where it isn't, and stays on screen until it has lifted.
TestCase {
    id: suite

    name: "Backdrop"
    when: windowShown
    // design-allow(size): a test's fixture, not a design value.
    width: 800
    // design-allow(size): a test's fixture, not a design value.
    height: 600
    visible: true

    K.Backdrop {
        id: words

        still: true
        width: suite.width
        height: suite.height

        K.Stack {
            centred: true

            K.GivesWay {
                id: sign

                after: K.Tokens.space.s20

                Item {
                    implicitWidth: K.Tokens.size.panel
                    implicitHeight: K.Tokens.space.s64
                }
            }

            Item {
                id: lines

                implicitWidth: K.Tokens.size.panel
                implicitHeight: 2 * K.Tokens.space.s64
            }
        }
    }

    K.Backdrop {
        id: questions

        scrim: "glass"
        still: true
        width: suite.width
        height: suite.height

        Item {
            id: page
        }
    }

    K.Backdrop {
        id: prompt

        scrim: "dim"
        open: false
        behind: words
        width: suite.width
        height: suite.height

        K.Dialog {
            id: dialog

            takesFocus: false
            caller: "KubaOS"
            title: "Authentication required"
            body: "Installing btop needs your password."
            bar: K.ButtonBar {
                protagonists: [
                    K.Button {
                        text: "Authenticate"
                    }
                ]
            }
        }
    }

    function test_the_words_are_centred() {
        tryVerify(() => lines.height > 0);

        tryVerify(() => lines.mapToItem(words, 0, 0).x === (suite.width - K.Tokens.size.panel) / 2);
        const tall = 3 * K.Tokens.space.s64 + K.Tokens.space.s20;
        tryCompare(sign.mapToItem(words, 0, 0), "y", (suite.height - tall) / 2);
    }

    function test_a_part_gives_way_to_a_short_screen_and_comes_back() {
        const tall = 3 * K.Tokens.space.s64 + K.Tokens.space.s20 + 2 * K.Tokens.space.s32;
        words.height = tall;
        tryCompare(sign, "gone", false);

        words.height = tall - 1;
        tryCompare(sign, "gone", true);
        tryVerify(() => Math.abs(lines.mapToItem(words, 0, 0).y - (words.height - lines.height) / 2) <= 0.5);

        words.height = suite.height;
        tryCompare(sign, "gone", false);
    }

    function test_the_questions_fill_their_card() {
        compare(page.mapToItem(questions, 0, 0).x, K.Tokens.space.s16);
        compare(page.mapToItem(questions, 0, 0).y, K.Tokens.space.s16);
        compare(page.width, suite.width - 2 * K.Tokens.space.s16);
        compare(page.height, suite.height - K.Tokens.space.s16 - K.Tokens.space.s12);
    }

    function test_a_prompt_s_glass_is_told_what_it_lies_over() {
        compare(dialog.behind, words);
    }

    function test_a_prompt_is_on_screen_until_it_has_faded() {
        verify(!prompt.showing);

        prompt.open = true;
        verify(prompt.showing);
        tryVerify(() => dialog.height > 0 && Math.abs(dialog.mapToItem(prompt, 0, 0).y - K.Look.centre(prompt.height - dialog.height, 1)) < 1);

        prompt.open = false;
        verify(prompt.showing);
        tryCompare(prompt, "showing", false);
    }
}
