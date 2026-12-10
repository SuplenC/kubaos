import QtQuick
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Polkit
import KubaOS.Components as K
import qs.services

// Polkit authentication agent and its dialog. Loaded only when
// Settings.polkitAgent is true; otherwise hyprpolkitagent handles requests.
// The keyboard starts in the field; Enter answers, Esc (or Cancel) cancels.
Scope {
    id: root

    readonly property AuthFlow flow: agent.flow
    // What the dialog says, kept while it fades out, once the request has gone.
    property var words: ({})
    // What PAM asks for, without the colon it ends its prompt with: "Password".
    readonly property string asked: (root.words.prompt ?? "").replace(/:\s*$/, "") || "Password"
    readonly property string who: root.words.who ?? ""
    // "Password for Kuba" reads; "Verification code for Kuba" doesn't, so any other prompt shows as
    // PAM wrote it, and who it is for goes under the body.
    readonly property bool forWho: root.who !== "" && root.asked.toLowerCase() === "password"
    readonly property bool invalid: root.words.invalid ?? false

    function respond(): void {
        if (!root.flow?.isResponseRequired)
            return;
        root.flow.submit(field.text);
        field.text = "";
        // Authenticate pressed from the keyboard holds the focus; a retry is typed in the field.
        field.forceActiveFocus();
    }

    Binding {
        target: root
        property: "words"
        when: root.flow !== null
        restoreMode: Binding.RestoreNone
        value: ({
                message: root.flow?.message ?? "",
                prompt: root.flow?.inputPrompt ?? "",
                who: root.flow?.selectedIdentity?.displayName ?? "",
                invalid: (root.flow?.failed ?? false) || (root.flow?.supplementaryIsError ?? false),
                note: root.flow?.failed ? "That didn't work. Fat fingers? Try again." : root.flow?.supplementaryMessage ?? "",
                secret: !(root.flow?.responseVisible ?? false)
            })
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
        visible: agent.isActive || scrim.showing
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

        K.Scrim {
            id: scrim

            anchors.fill: parent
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
                    invalid: root.invalid

                    K.Field {
                        id: field

                        icon: "key"
                        secret: root.words.secret ?? true
                        status: root.invalid ? "Invalid" : "Normal"
                    }
                }
            }
        }
    }
}
