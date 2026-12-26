import QtQuick
import KubaOS.Components as K

// Choice cards as one set: `kubaos-ui`'s `card::choice_group`. `columns` across, `space.s16` apart
// both ways, each column a whole-device-pixel share of the room, and the cards of a row one height.
// Which card is picked is the app's, told by each card's `picked`.
//
// The set is one stop for Tab: the card the keyboard is on, else the picked card in a set of one,
// else the card the keyboard was last on, else the first enabled card. ← → or h l move the keyboard
// a card, ↑ ↓ or j k a row, Home and End to the ends, past disabled cards; in a set of one each card reached is picked, as
// radios are. Space and Enter pick or turn the card the keyboard is on.
K.Grid {
    id: root

    // The card the keyboard was last on, by its place among the cards.
    property int at: -1

    // The cards, in their order.
    readonly property var cards: root.children.filter(child => child.picks !== undefined && child.picked !== undefined)
    readonly property bool one: root.cards.length > 0 && root.cards[0].picks === "one"
    // The card Tab stops on.
    readonly property int stop: {
        const usable = root.cards.map(card => card.enabled);
        const focused = root.cards.findIndex(card => card.activeFocus);
        if (focused >= 0)
            return focused;
        const picked = root.one ? root.cards.findIndex((card, i) => usable[i] && card.checked) : -1;
        if (picked >= 0)
            return picked;
        return root.at >= 0 && usable[root.at] ? root.at : usable.indexOf(true);
    }

    // Moves the keyboard to the card at `to`, or past disabled ones `toward` the end it heads for;
    // in a set of one, picks it.
    function reach(to: int, toward: int): void {
        let next = to;
        while (next >= 0 && next < root.cards.length && !root.cards[next].enabled)
            next += toward;
        if (next < 0 || next >= root.cards.length)
            return;
        root.at = next;
        root.cards[next].forceActiveFocus(toward > 0 ? Qt.TabFocusReason : Qt.BacktabFocusReason);
        if (root.one && !root.cards[next].checked)
            root.cards[next].picked();
    }

    // Only the stop takes Tab; the arrows move between the cards.
    function restop(): void {
        root.cards.forEach((card, i) => card.activeFocusOnTab = i === root.stop && card.enabled);
    }

    columns: 2
    gap: Tokens.space.s16
    level: true

    onStopChanged: root.restop()
    onCardsChanged: root.restop()
    Component.onCompleted: root.restop()

    Keys.onPressed: event => {
        const from = root.cards.findIndex(card => card.activeFocus);
        if (from < 0)
            return;
        const k = event.key;
        const by = k === Qt.Key_Left || k === Qt.Key_H ? -1 : k === Qt.Key_Right || k === Qt.Key_L ? 1 : k === Qt.Key_Up || k === Qt.Key_K ? -root.columns : k === Qt.Key_Down || k === Qt.Key_J ? root.columns : 0;
        if (by !== 0)
            root.reach(from + by, Math.sign(by));
        else if (k === Qt.Key_Home)
            root.reach(0, 1);
        else if (k === Qt.Key_End)
            root.reach(root.cards.length - 1, -1);
        else
            return;
        event.accepted = true;
    }
}
