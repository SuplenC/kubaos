// KubaOS: a faded run of layers, drawn apart, laid over the frame at the strength its stops give
// each row, or each column: the first stop's before it, the last one's after it, and straight between two.

@group(0) @binding(0) var picture: texture_2d<f32>;

struct Stops {
    @location(0) at: vec4<f32>,
    @location(1) alpha: vec4<f32>,
    @location(2) across: u32,
}

struct Covered {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) at: vec4<f32>,
    @location(1) @interpolate(flat) alpha: vec4<f32>,
    @location(2) @interpolate(flat) across: u32,
}

// One triangle over the whole frame, which the scissor cuts to the fade's bounds.
@vertex
fn vs_main(@builtin(vertex_index) index: u32, stops: Stops) -> Covered {
    let corner = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));

    var out: Covered;
    out.position = vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
    out.at = stops.at;
    out.alpha = stops.alpha;
    out.across = stops.across;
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

@fragment
fn fs_main(in: Covered) -> @location(0) vec4<f32> {
    let drawn = textureLoad(picture, vec2<i32>(in.position.xy), 0);
    let along = select(in.position.y, in.position.x, in.across == 1u);
    return drawn * strength(along, in.at, in.alpha);
}
