import QtQuick
import KubaOS.Components as K

// Words centred in their room: `kubaos-ui`'s `text::wrapped::centred`. As wide as themselves on one line,
// as wide as the room once they break onto more, each line in its middle. They sit in a layout
// whose children are centred.
K.Text {
    readonly property bool fillWidth: lines.length > 1

    horizontalAlignment: Text.AlignHCenter
}
