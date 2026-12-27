import QtQuick

// Stand-in for the node type's flags, with Quickshell's values, which a node's `type` combines.
QtObject {
    enum Flag {
        Untracked = 0,
        Audio = 1,
        Video = 2,
        Stream = 4,
        Source = 8,
        Sink = 16
    }
}
