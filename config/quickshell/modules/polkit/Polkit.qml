import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Polkit
import KubaOS.Components as K
import qs.services

// Polkit authentication agent and its dialog. Loaded only when
// Settings.polkitAgent is true; otherwise hyprpolkitagent handles requests.
// The keyboard starts in the field; Enter answers, Esc (or Cancel) cancels. Where a security key
// with a fingerprint sensor answers too, the field ends in the lock's reader mark.
Scope {
    id: root

    readonly property AuthFlow flow: agent.flow
    // What the request says now, or null once it has gone.
    readonly property var said: root.flow ? {
        message: root.flow.message,
        who: root.flow.selectedIdentity?.displayName ?? "",
        invalid: root.flow.failed || root.flow.supplementaryIsError,
        // What the key waits for says what to do next, so it goes before what went wrong.
        note: conversation.cue !== "" || !root.flow.failed ? conversation.note : "That didn't work. Fat fingers? Try again.",
        noteInvalid: conversation.cue === "" && (root.flow.failed || root.flow.supplementaryIsError),
        secret: !root.flow.responseVisible
    } : null
    // What the dialog says: the last the request said, so it keeps its words while it fades out.
    property var words: ({})
    // What PAM asks for: "Password" until it says.
    readonly property string asked: conversation.asked || "Password"
    readonly property string who: root.words.who ?? ""
    // "Password for Kuba" reads; "Verification code for Kuba" doesn't, so any other prompt shows as
    // PAM wrote it, and who it is for goes under the body.
    readonly property bool forWho: root.who !== "" && root.asked.toLowerCase() === "password"
    readonly property bool invalid: root.words.invalid ?? false

    onSaidChanged: {
        if (root.said)
            root.words = root.said;
    }

    function respond(): void {
        if (!root.flow?.isResponseRequired)
            return;
        conversation.typed();
        root.flow.submit(field.text);
        field.text = "";
        // Authenticate pressed from the keyboard holds the focus; a retry is typed in the field.
        field.forceActiveFocus();
    }

    Conversation {
        id: conversation

        flow: root.flow
    }

    PolkitAgent {
        id: agent

        // A request starts and ends on an empty field, one that comes while the last one's dialog
        // is still fading out included.
        onIsActiveChanged: {
            field.text = "";
            if (agent.isActive)
                field.forceActiveFocus();
        }
    }

    PanelWindow {
        screen: Hypr.focusedScreen
        // Kept up while the dialog fades out, once the request has gone.
        visible: agent.isActive || backdrop.showing
        color: "transparent"
        exclusionMode: ExclusionMode.Ignore
        anchors {
            top: true
            bottom: true
            left: true
            right: true
        }
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.keyboardFocus: agent.isActive ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
        WlrLayershell.namespace: "qs-polkit"
        onVisibleChanged: if (visible)
            field.forceActiveFocus()

        K.Backdrop {
            id: backdrop

            anchors.fill: parent
            scrim: "dim"
            open: agent.isActive

            K.Dialog {
                // Polkit's request names no app: KubaOS asks, under the shield that says it asks
                // for rights.
                caller: "KubaOS"
                glyph: "admin_panel_settings"
                title: "Authentication required"
                body: {
                    const message = root.words.message ?? "";
                    return root.forWho || root.who === "" ? message : `${message}\nAs ${root.who}`;
                }
                onDismissed: root.flow?.cancelAuthenticationRequest()
                bar: K.ButtonBar {
                    antagonists: [
                        K.Button {
                            text: "Cancel"
                            onActivated: root.flow?.cancelAuthenticationRequest()
                        }
                    ]
                    protagonists: [
                        K.Button {
                            text: "Authenticate"
                            enabled: root.flow?.isResponseRequired ?? false
                            onActivated: root.respond()
                        }
                    ]
                }

                K.Labelled {
                    label: root.forWho ? `${root.asked} for ${root.who}` : root.asked
                    note: root.words.note ?? ""
                    invalid: root.words.noteInvalid ?? false

                    K.Field {
                        id: field

                        icon: "key"
                        trailing: conversation.reader ? "fingerprint" : ""
                        trailingColor: conversation.unknown ? K.Tokens.color.error : K.Tokens.color.primary
                        placeholder: conversation.unknown ? "Finger not recognised" : ""
                        secret: root.words.secret ?? true
                        status: root.invalid ? "Invalid" : "Normal"
                        onTextChanged: {
                            if (field.text !== "")
                                conversation.typed();
                        }
                    }
                }
            }
        }
    }
}
