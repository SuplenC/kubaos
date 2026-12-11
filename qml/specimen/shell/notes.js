.pragma library
.import "../sections/samples.js" as Samples

// The notifications the "Shell only" page's samples show, with the words of the mockups' own
// (`design/mockups/src/pages/notifications.ts` and its Notification pages), so the mockups' check
// finds each one's twin.

var photo = Qt.resolvedUrl("../../../crates/kubaos-kobo/assets/wallpaper.jpg").toString();

var ola = { app: "Slack", summary: "Ola", body: "Stand-up moved to 10:30 tomorrow.", when: "21:47", unread: true };
var ania = { app: "Slack", summary: "Ania", body: "Pushed the fix for the bar, can you check it before the stand-up?", when: "21:46", main: "Reply", unread: true };
var marco = { app: "Slack", summary: "Marco", body: "Lunch at 13:00?", when: "21:44", unread: true };
var deploys = { app: "Slack", summary: "#deploys", body: "kubaos-ui 0.4 is out on the staging mirror.", when: "20:58", unread: true };
var build = {
    app: "Ghostty",
    summary: "Build finished",
    body: "kubaos-ui and kubaos-specimen built in 41 s; 312 tests passed, none skipped. The specimen's shots changed for the components page.",
    when: "21:41",
    main: "Open",
    others: ["Open log"],
    unread: true,
    photo: photo
};
var kubaOne = { app: "Signal", summary: "Kuba", body: "Or ramen at Ippudo, if Fuunji is full.", when: "12:08" };
var kubaTwo = { app: "Signal", summary: "Kuba", body: "Lunch at Fuunji? The queue is short today.", when: "12:08" };
var battery = {
    app: "KubaOS",
    summary: "Battery at 20%",
    body: "Plug in soon, or switch to Power Saver. At this rate it lasts about 40 min; Power Saver dims the screen and slows the apps in the background to stretch it.",
    when: "Yesterday 19:30"
};
var update = { app: "KubaOS", summary: "Update ready", body: "KubaOS 0.9 is ready to install.", when: "Yesterday 19:30" };
var critical = { app: "KubaOS", summary: "Battery at 5%", body: "Plug in now: it suspends in 3 min.", when: "21:48", main: "Power Saver", unread: true, critical: true };

var slack = [ola, ania, marco, deploys];
var signal = [kubaOne, kubaTwo];
var kubaos = [battery, update];
// Several from one app, as a popup shows them: the newest's words and their count.
var three = changed(marco, { count: 3 });

// `note` with `changes` made to it.
function changed(note, changes) {
    return Object.assign({}, note, changes);
}

// `note` with its `part` short, long and translated, as a page's content section shows it.
function lengths(note, part, short, long) {
    return [short, long, Samples.translated(long)].map(words => changed(note, { [part]: words }));
}
