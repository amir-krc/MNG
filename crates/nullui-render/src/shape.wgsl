// Fills (kind 0) and shadows (kind 1).

// Error function, accurate enough for a shadow edge.
fn erf(x: f32) -> f32 {
    let a = abs(x);
    var t = 1.0 + (0.278393 + (0.230389 + 0.078108 * a * a) * a) * a;
    t *= t;
    return sign(x) * (1.0 - 1.0 / (t * t));
}

@fragment
fn shape(in: Varying) -> @location(0) vec4<f32> {
    let point = in.position.xy;
    var coverage: f32;
    if in.params.w == 0.0 {
        coverage = clamp(0.5 - distance_to(point, in.rect, in.params.x), 0.0, 1.0);
    } else {
        let moved = vec4<f32>(in.rect.xy + in.extra.yz, in.rect.zw);
        let sigma = max(in.params.y * 0.5, 0.5);
        coverage = 0.5 - 0.5 * erf(distance_to(point, moved, in.params.x) / (sigma * 1.4142));
        // The shadow stays outside the shape that casts it.
        coverage *= clamp(distance_to(point, in.rect, in.params.x) + 0.5, 0.0, 1.0);
    }
    return vec4<f32>(in.color.rgb, in.color.a * coverage * clipped(point, in.extra.x));
}
