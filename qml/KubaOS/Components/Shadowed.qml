import QtQuick
import KubaOS.Components as K

// The shadow a part that brings its own fill casts, with none of a recipe's fill or line, laid
// under the part: `kubaos-ui`'s `elevation::shadowed`. It casts the glass's two layers (`"glass"`,
// a window's), a step's two as `Raised` casts them (`"step"`, at `step`), or the lifted one
// straight under it (`"lifted"`, a thing lifted off what it lay on). None of it lies under the
// part's own box.
Item {
    id: root

    // Which shadow: `glass`, `step` or `lifted`.
    property string cast: "glass"
    // The step a `step` shadow is cast from, 1 to `Tokens.elevation.steps`.
    property int step: 2
    // The part's corner radius.
    property real corner: K.Tokens.radius.control
    // The part's fill is opaque, so the shadow runs on under its edge rather than being cut there,
    // where the fill's antialiased edge and the cut's would each let a share of the background
    // through.
    property bool opaque: false

    BoxShadow {
        corner: root.corner
        opaque: root.opaque
        nearY: root.cast === "glass" ? K.Tokens.shadow.glass_contact.y : root.cast === "step" ? K.Tokens.elevation.contact.y + root.step * K.Tokens.elevation.contact.y_step : 0
        nearBlur: root.cast === "glass" ? K.Tokens.shadow.glass_contact.blur : root.cast === "step" ? K.Tokens.elevation.contact.blur + root.step * K.Tokens.elevation.contact.blur_step : 0
        nearOpacity: root.cast === "glass" ? K.Tokens.shadow.glass_contact.opacity : root.cast === "step" ? K.Tokens.elevation.contact.opacity : 0
        farY: root.cast === "glass" ? K.Tokens.shadow.glass.y : root.cast === "step" ? K.Tokens.elevation.ambient.y + root.step * K.Tokens.elevation.ambient.y_step : K.Tokens.shadow.lifted.y
        farBlur: root.cast === "glass" ? K.Tokens.shadow.glass.blur : root.cast === "step" ? K.Tokens.elevation.ambient.blur + root.step * K.Tokens.elevation.ambient.blur_step : K.Tokens.shadow.lifted.blur
        farOpacity: root.cast === "glass" ? K.Tokens.shadow.glass.opacity : root.cast === "step" ? K.Tokens.elevation.ambient.opacity : K.Tokens.shadow.lifted.opacity
    }
}
