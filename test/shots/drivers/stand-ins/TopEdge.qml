import QtQuick

// Stand-in for the top edge over a full-screen window: a shot has no pointer to touch it, so a
// driver calls `touched` itself.
Item {
    property var screen

    signal touched
}
