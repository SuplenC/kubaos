#version 440

// A picture drawn through another's alpha, each laid over the box as `cover` lays it: a wallpaper's
// city, cut out of the sky behind it. Where the cut-out is opaque it is the picture's own pixels,
// so laid over the picture it changes nothing.

layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;

layout(std140, binding = 0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    // How much of each shows across the box and down it, 1 all of it: `cover` cuts the rest off
    // evenly at either side.
    vec2 pictureShare;
    vec2 cutoutShare;
    // The city's brightness, under 1 while a dim over the picture darkens it as much.
    float brightness;
};

layout(binding = 1) uniform sampler2D picture;
layout(binding = 2) uniform sampler2D cutout;

void main() {
    vec2 at = qt_TexCoord0 - 0.5;
    float city = texture(cutout, at * cutoutShare + 0.5).a;
    vec4 drawn = texture(picture, at * pictureShare + 0.5) * (city * qt_Opacity);
    fragColor = vec4(drawn.rgb * brightness, drawn.a);
}
