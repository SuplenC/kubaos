import QtQuick
import KubaOS.Components as K

// Choice cards as one set: `kubaos-ui`'s `card::choice_group`. `columns` across, `space.s16` apart
// both ways, each column a whole-device-pixel share of the room, and the cards of a row one height.
// Which card is picked, and which has the keyboard, is the app's.
K.Grid {
    columns: 2
    gap: Tokens.space.s16
    level: true
}
