// A picture covering a rounded rectangle, cropped about its center.

@group(1) @binding(0) var picture: texture_2d<f32>;
@group(1) @binding(1) var picture_sampler: sampler;

@fragment
fn image(in: Varying) -> @location(0) vec4<f32> {
    let point = in.position.xy;
    let size = vec2<f32>(textureDimensions(picture));
    let grow = max(in.rect.z / size.x, in.rect.w / size.y);
    let uv = (point - in.rect.xy - in.rect.zw * 0.5) / (size * grow) + 0.5;
    let texel = textureSampleLevel(picture, picture_sampler, uv, 0.0);
    let coverage = clamp(0.5 - distance_to(point, in.rect, in.params.x), 0.0, 1.0);
    return vec4<f32>(texel.rgb, texel.a * coverage * clipped(point, in.extra.x));
}
