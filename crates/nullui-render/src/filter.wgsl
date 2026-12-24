// Full-screen passes: halving, one direction of a Gaussian, and the final copy.

struct Pass { step: vec2<f32>, sigma: f32, srgb_target: f32 }

@group(0) @binding(0) var<uniform> settings: Pass;
@group(0) @binding(1) var source: texture_2d<f32>;
@group(0) @binding(2) var source_sampler: sampler;

struct Varying {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vertex(@builtin(vertex_index) index: u32) -> Varying {
    let uv = vec2<f32>(f32((index << 1u) & 2u), f32(index & 2u));
    return Varying(vec4<f32>(uv * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0), 0.0, 1.0), uv);
}

fn read(uv: vec2<f32>) -> vec4<f32> {
    return textureSampleLevel(source, source_sampler, uv, 0.0);
}

// Four bilinear taps; `step` is half a source texel.
@fragment
fn halve(in: Varying) -> @location(0) vec4<f32> {
    let s = settings.step;
    return (read(in.uv + s) + read(in.uv - s) + read(in.uv + vec2<f32>(s.x, -s.y))
        + read(in.uv + vec2<f32>(-s.x, s.y))) * 0.25;
}

// `step` is one source texel along the blur direction.
@fragment
fn gaussian(in: Varying) -> @location(0) vec4<f32> {
    var sum = read(in.uv);
    var total = 1.0;
    let reach = i32(ceil(settings.sigma * 2.5));
    for (var i = 1; i <= reach; i++) {
        let x = f32(i) / max(settings.sigma, 0.001);
        let weight = exp(-0.5 * x * x);
        sum += (read(in.uv + settings.step * f32(i)) + read(in.uv - settings.step * f32(i))) * weight;
        total += 2.0 * weight;
    }
    return sum / total;
}

fn linear(value: vec3<f32>) -> vec3<f32> {
    let low = value / 12.92;
    let high = pow((value + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, value <= vec3<f32>(0.04045));
}

@fragment
fn present(in: Varying) -> @location(0) vec4<f32> {
    var color = read(in.uv);
    if settings.srgb_target > 0.5 {
        color = vec4<f32>(linear(color.rgb), color.a);
    }
    return color;
}
