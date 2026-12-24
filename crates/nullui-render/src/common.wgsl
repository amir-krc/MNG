struct Globals { viewport: vec2<f32>, srgb_target: f32, scale: f32 }

@group(0) @binding(0) var<uniform> globals: Globals;
// Two entries per clip: (x, y, width, height), then (radius, parent, 0, 0).
@group(0) @binding(1) var<uniform> clips: array<vec4<f32>, 128>;

struct Instance {
    @location(0) rect: vec4<f32>,
    // radius, blur, refraction, kind
    @location(1) params: vec4<f32>,
    @location(2) color: vec4<f32>,
    // clip index (0 = none), offset x, offset y, unused
    @location(3) extra: vec4<f32>,
}

struct Varying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) params: vec4<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) extra: vec4<f32>,
}

// Covers the shape, grown so that soft shadows and antialiasing fit.
@vertex
fn vertex(@builtin(vertex_index) index: u32, instance: Instance) -> Varying {
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u));
    var low = instance.rect.xy - vec2<f32>(1.0);
    var high = instance.rect.xy + instance.rect.zw + vec2<f32>(1.0);
    if instance.params.w == 1.0 {
        let reach = vec2<f32>(instance.params.y * 1.5);
        low += instance.extra.yz - reach;
        high += instance.extra.yz + reach;
    }
    let point = mix(low, high, corner);
    let clip = point / globals.viewport * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    return Varying(vec4<f32>(clip, 0.0, 1.0), instance.rect, instance.params,
                   instance.color, instance.extra);
}

// Signed distance to a rounded rectangle, negative inside.
fn distance_to(point: vec2<f32>, rect: vec4<f32>, radius: f32) -> f32 {
    let half = rect.zw * 0.5;
    let r = clamp(radius, 0.0, min(half.x, half.y));
    let q = abs(point - rect.xy - half) - half + vec2<f32>(r);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

// How much of the pixel survives the clip chain that starts at `first`.
fn clipped(point: vec2<f32>, first: f32) -> f32 {
    var index = i32(first);
    var coverage = 1.0;
    for (var depth = 0; depth < 64 && index > 0; depth++) {
        let rect = clips[index * 2];
        let shape = clips[index * 2 + 1];
        coverage *= clamp(0.5 - distance_to(point, rect, shape.x), 0.0, 1.0);
        index = i32(shape.y);
    }
    return coverage;
}
