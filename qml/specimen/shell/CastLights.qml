import QtQuick
import KubaOS.Components as K

// The "Shell only" page's shadows and lights a part casts itself: through `BoxShadow`, where its
// shadow moves with something other than a step of the elevation ladder (a gallery frame on its
// wall, behind and in front, and a glow in a tone, as the gallery's lamp casts it), and through
// `RadialLight`, the light that lamp casts on its wall, faint and dithered.
K.Section {
    id: root

    title: "BoxShadow and RadialLight"
    description: "A frame's shadow by the elevation tokens, one step and four steps up, as the gallery's frames cast it behind and in front; a glow in primary, near and far, as a lit tube casts it; and the faint light such a lamp casts on the dark wall, falling off with no rings."

    // A part `step` steps up the ladder, its shadow only the ambient layer, as a frame's is.
    component Frame: Rectangle {
        id: frame

        property int step: 1

        implicitWidth: 2 * K.Tokens.size.thumbnail_width
        implicitHeight: 2 * K.Tokens.size.thumbnail_height
        radius: K.Tokens.radius.surface
        color: K.Tokens.color.surface_container_high

        K.BoxShadow {
            z: -1
            corner: frame.radius
            opaque: true
            farY: K.Tokens.elevation.ambient.y + frame.step * K.Tokens.elevation.ambient.y_step
            farBlur: K.Tokens.elevation.ambient.blur + frame.step * K.Tokens.elevation.ambient.blur_step
            farOpacity: K.Tokens.elevation.ambient.opacity
        }
    }

    K.Flow {
        gap: K.Tokens.space.s48

        Frame {
        }

        Frame {
            step: 4
        }

        // A tube lit in `primary`, its glow near and far as a lit control's.
        Rectangle {
            id: tube

            implicitWidth: 2 * K.Tokens.size.thumbnail_width
            implicitHeight: K.Tokens.space.s4
            radius: tube.height / 2
            color: K.Tokens.color.primary

            K.BoxShadow {
                z: -1
                corner: tube.radius
                color: K.Tokens.color.primary
                nearBlur: K.Tokens.focus.near
                nearOpacity: K.Tokens.focus.near_opacity
                farBlur: K.Tokens.focus.far
                farOpacity: K.Tokens.focus.far_opacity
            }
        }

        // The lamp's light, as faint as the gallery's lit room casts it.
        K.RadialLight {
            implicitWidth: 4 * K.Tokens.size.thumbnail_width
            implicitHeight: 2 * K.Tokens.size.thumbnail_height
            color: K.Tokens.color.primary
            strength: K.Tokens.opacity.lamp_dark
            falloff: K.Tokens.scale.gallery_light_falloff
        }
    }
}
