import QtQuick
import KubaOS.Components as K
import qs.services

// While the home is a live preview of a KubaOS checkout: its symbol alone, in
// the preview's cold tint. The hint gives the branch, the commit and the way
// back; a click opens the Command menu at "Back to the release".
QuietItem {
    id: root

    symbol: "code"
    label: "Back to the release"
    called: "the preview"
    wanted: Preview.active
    lone: true
    tone: "preview"
    tooltip: {
        const at = Preview.dirty ? `${Preview.commit} with uncommitted changes` : Preview.commit;
        const start = new Date(Preview.since);
        // The day too, once it isn't today's.
        const today = start.toDateString() === Time.now.toDateString();
        const format = today ? Time.timeFormat : `${Time.shortDateFormat} ${Time.timeFormat}`;
        const since = Preview.since > 0 ? `, since ${Qt.formatDateTime(start, format)}` : "";
        const of = Preview.branch !== "" ? `${Preview.branch} at ${at}` : at;
        return `Live preview of ${of}${since}. Click to go back to the release`;
    }
    onClicked: MenuRequests.open("Back to the release")

    K.Icon {
        name: "code"
        size: K.Tokens.icon.s16
        color: root.ink
    }
}
