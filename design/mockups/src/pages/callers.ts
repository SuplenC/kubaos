// Who asks in the system's own dialogs: each dialog's head names one of these, as an app's dialog
// names its app (`lib/dialog.ts`). KubaOS and Kōbō show KubaOS's mark, Kōbō having no mark of its
// own; Settings, with no icon of its own yet, shows its symbol.

import mark from "../../../../crates/kubaos-kobo/assets/logo/kubaos-mark.svg?url";
import type { Caller } from "../lib/dialog.ts";

/** The system itself: a restart, or rights asked for (polkit) by no app it names. */
export const KUBAOS: Caller = { name: "KubaOS", picture: mark };

/** The installer and its setup. */
export const KOBO: Caller = { name: "Kōbō", picture: mark };

export const SETTINGS: Caller = { name: "Settings", glyph: "settings" };

/** The file manager, deleting. */
export const FILES: Caller = { name: "Files", glyph: "folder" };

/** An editor, closing with changes unsaved. */
export const EDITOR: Caller = { name: "Zed", glyph: "code" };
