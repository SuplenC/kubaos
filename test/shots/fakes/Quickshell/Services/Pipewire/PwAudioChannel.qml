pragma Singleton

import QtQuick

// Stand-in for the channel names: a test's channels are their names already.
QtObject {
    function toString(channel: var): string {
        return String(channel);
    }
}
