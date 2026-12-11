// KubaOS: a faded run of layers, drawn apart, laid over the frame at the strength its stops give
// each row, or each column: the first stop's before it, the last one's after it, and straight between two. Or whole within a
// rectangle with rounded corners, `at` its left, top, width and height and `alpha` their radius.

const ACROSS: u32 = 1u;
const ROUNDED: u32 = 2u;

@group(0) @binding(0) var picture: texture_2d<f32>;

struct Stops {
    @location(0) at: vec4<f32>,
    @location(1) alpha: vec4<f32>,
    @location(2) kind: u32,
}

struct Covered {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) at: vec4<f32>,
    @location(1) @interpolate(flat) alpha: vec4<f32>,
    @location(2) @interpolate(flat) kind: u32,
}

// One triangle over the whole frame, which the scissor cuts to the fade's bounds.
@vertex
fn vs_main(@builtin(vertex_index) index: u32, stops: Stops) -> Covered {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));

    var out: Covered;
    out.position = vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
    out.at = stops.at;
    out.alpha = stops.alpha;
    out.kind = stops.kind;
    return out;
}

fn between(y: f32, from_at: f32, to_at: f32, from_alpha: f32, to_alpha: f32) -> f32 {
    return mix(from_alpha, to_alpha, (y - from_at) / max(to_at - from_at, 0.0001));
}

fn strength(y: f32, at: vec4<f32>, alpha: vec4<f32>) -> f32 {
    if y <= at.x {
        return alpha.x;
    }
    if y < at.y {
        return between(y, at.x, at.y, alpha.x, alpha.y);
    }
    if y < at.z {
        return between(y, at.y, at.z, alpha.y, alpha.z);
    }
    if y < at.w {
        return between(y, at.z, at.w, alpha.z, alpha.w);
    }
    return alpha.w;
}

// How much of the pixel at `at` is inside `bounds` with its corners at `radius`.
fn inside(at: vec2<f32>, bounds: vec4<f32>, radius: f32) -> f32 {
    let half = bounds.zw / 2.0;
    let past = abs(at - bounds.xy - half) - half + radius;
    let away = length(max(past, vec2<f32>(0.0))) + min(max(past.x, past.y), 0.0) - radius;
    return clamp(0.5 - away, 0.0, 1.0);
}

@fragment
fn fs_main(in: Covered) -> @location(0) vec4<f32> {
    let drawn = textureLoad(picture, vec2<i32>(in.position.xy), 0);
    if in.kind == ROUNDED {
        return drawn * inside(in.position.xy, in.at, in.alpha.x);
    }
    let along = select(in.position.y, in.position.x, in.kind == ACROSS);
    return drawn * strength(along, in.at, in.alpha);
}
