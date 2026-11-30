// PHOENIX PATCH (blur): `backdrop-filter: blur()`. Two separable gaussian passes over a copy
// of the frame region at reduced resolution, then a rounded-rectangle composite.

struct BlurParams {
    step: vec2<f32>,
    spread: vec2<f32>,
    sigma: f32,
    radius: f32,
    viewport: vec2<f32>,
    bounds: vec4<f32>,
    clip: vec4<f32>,
    radii: vec4<f32>,
    region: vec4<f32>,
    opacity: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
}

@group(0) @binding(0) var<uniform> blur: BlurParams;
@group(0) @binding(1) var t_src: texture_2d<f32>;
@group(0) @binding(2) var s_src: sampler;

struct FullVarying {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_full(@builtin(vertex_index) index: u32) -> FullVarying {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    var out: FullVarying;
    out.position = vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    return out;
}

@fragment
fn fs_blur(input: FullVarying) -> @location(0) vec4<f32> {
    let r = i32(blur.radius);
    let two_var = 2.0 * blur.sigma * blur.sigma;
    var acc = vec4<f32>(0.0);
    var total = 0.0;
    for (var k = -r; k <= r; k++) {
        let d = f32(k);
        let w = exp(-d * d / two_var);
        let uv = input.uv + blur.step * d;
        acc += w * 0.5 * (textureSampleLevel(t_src, s_src, uv + blur.spread, 0.0)
            + textureSampleLevel(t_src, s_src, uv - blur.spread, 0.0));
        total += w;
    }
    return acc / total;
}

struct CompositeVarying {
    @builtin(position) position: vec4<f32>,
}

@vertex
fn vs_composite(@builtin(vertex_index) index: u32) -> CompositeVarying {
    let unit = vec2<f32>(f32(index & 1u), f32((index >> 1u) & 1u));
    let device = blur.bounds.xy + unit * blur.bounds.zw;
    var out: CompositeVarying;
    out.position = vec4<f32>(device / blur.viewport * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0);
    return out;
}

fn rounded_distance(pos: vec2<f32>, origin: vec2<f32>, size: vec2<f32>, radii: vec4<f32>) -> f32 {
    let half = size * 0.5;
    let center = origin + half;
    let p = pos - center;
    var radius = radii.x;
    if (p.x >= 0.0 && p.y < 0.0) {
        radius = radii.y;
    } else if (p.x >= 0.0 && p.y >= 0.0) {
        radius = radii.z;
    } else if (p.x < 0.0 && p.y >= 0.0) {
        radius = radii.w;
    }
    let q = abs(p) - half + vec2<f32>(radius);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - radius;
}

@fragment
fn fs_composite(input: CompositeVarying) -> @location(0) vec4<f32> {
    let p = input.position.xy;
    if (p.x < blur.clip.x || p.y < blur.clip.y
        || p.x > blur.clip.x + blur.clip.z || p.y > blur.clip.y + blur.clip.w) {
        discard;
    }
    let coverage = saturate(0.5 - rounded_distance(p, blur.bounds.xy, blur.bounds.zw, blur.radii));
    let uv = (p - blur.region.xy) * blur.region.zw;
    let color = textureSampleLevel(t_src, s_src, uv, 0.0);
    return color * coverage * blur.opacity;
}
