import KubaOS.Components as K

// Samples under their name, as the Field's and the Note's sections show them.
K.Stack {
    id: root

    default property alias samples: samples.data
    property string name

    gap: K.Tokens.space.s8

    K.Text {
        text: root.name
        style: K.Tokens.type.label
        color: K.Tokens.color.on_surface_variant
    }

    K.Flow {
        id: samples

        gap: K.Tokens.space.s16
    }
}
