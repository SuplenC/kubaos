import QtQuick
import KubaOS.Components as K

// Choice cards as one set: `kubaos-ui`'s `card::choice_group`. `columns` across, `space.s16` apart
// both ways, each column a whole-device-pixel share of the room, and the cards of a row one height.
// Which card is picked is the app's, told by each card's `picked`.
//
// The set is one stop for Tab: the card the keyboard is on, else the picked card in a set of one,
// else the card last pressed or last visited by the keyboard, else the first enabled card. ← → or
// h l move the keyboard a card, ↑ ↓ or j k a row, Home and End to the ends, past disabled cards; in
// a set of one each card reached is picked, as radios are. Space and Enter pick or turn the card
// the keyboard is on.
K.Grid {
    id: root

    // The card last pressed or last visited by the keyboard.
    property Item at: null

    // The cards; their order is read by `ordered()` when it is needed, since a Repeater that gains
    // a card restacks it among the others without telling.
    readonly property var cards: root.children.filter(root.isCard)
    readonly property bool one: root.cards.length > 0 && root.cards[0].picks === "one"
    // Counts the times the cards were read again after a change, so `stop` reads their order
    // once a Repeater has restacked a card it gained.
    property int restacked: 0
    // The card a pointer holds down.
    readonly property Item pressed: root.cards.find(card => card.pointerDown) ?? null
    // The card Tab stops on.
    readonly property Item stop: {
        root.restacked;
        const focused = root.cards.find(card => card.activeFocus);
        if (focused)
            return focused;
        const picked = root.one ? root.cards.find(card => card.enabled && card.checked) : undefined;
        if (picked)
            return picked;
        if (root.at && root.at.enabled && root.cards.includes(root.at))
            return root.at;
        return root.ordered().find(card => card.enabled) ?? null;
    }

    function isCard(child: Item): bool {
        return child.picks !== undefined && child.picked !== undefined;
    }

    // The cards in their order now.
    function ordered(): var {
        return root.children.filter(root.isCard);
    }

    // Moves the keyboard to the card at `to` among `cards`, or past disabled ones `toward` the end
    // it heads for; in a set of one, picks it.
    function reach(cards: var, to: int, toward: int): void {
        let next = to;
        while (next >= 0 && next < cards.length && !cards[next].enabled)
            next += toward;
        if (next < 0 || next >= cards.length)
            return;
        root.at = cards[next];
        cards[next].forceActiveFocus(toward > 0 ? Qt.TabFocusReason : Qt.BacktabFocusReason);
        if (root.one && !cards[next].checked)
            cards[next].picked();
    }

    // Reads the stop again once the cards have settled: a Repeater restacks a card it gains after
    // telling of it, and says nothing then.
    function reread(): void {
        // The call can arrive once the set is torn down, when `root` is gone.
        if (!root)
            return;
        root.restacked += 1;
    }

    // Only the stop takes Tab; the arrows move between the cards.
    function restop(): void {
        root.cards.forEach(card => card.activeFocusOnTab = card === root.stop && card.enabled);
    }

    columns: 2
    gap: Tokens.space.s16
    level: true

    onStopChanged: root.restop()
    onCardsChanged: {
        root.restop();
        Qt.callLater(root.reread);
    }
    Component.onCompleted: root.restop()

    onPressedChanged: {
        if (root.pressed)
            root.at = root.pressed;
    }
    Keys.onPressed: event => {
        const cards = root.ordered();
        const from = cards.findIndex(card => card.activeFocus);
        if (from < 0)
            return;
        const k = event.key;
        const by = k === Qt.Key_Left || k === Qt.Key_H ? -1 : k === Qt.Key_Right || k === Qt.Key_L ? 1 : k === Qt.Key_Up || k === Qt.Key_K ? -root.columns : k === Qt.Key_Down || k === Qt.Key_J ? root.columns : 0;
        if (by !== 0)
            root.reach(cards, from + by, Math.sign(by));
        else if (k === Qt.Key_Home)
            root.reach(cards, 0, 1);
        else if (k === Qt.Key_End)
            root.reach(cards, cards.length - 1, -1);
        else
            return;
        event.accepted = true;
    }
}
