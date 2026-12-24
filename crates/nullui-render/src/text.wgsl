// A rasterized run of text, one texel per pixel.

@group(1) @binding(0) var ink: texture_2d<f32>;
@group(1) @binding(1) var ink_sampler: sampler;

@fragment
fn text(in: Varying) -> @location(0) vec4<f32> {
    let uv = (in.position.xy - in.rect.xy) / in.rect.zw;
    var texel = textureSampleLevel(ink, ink_sampler, uv, 0.0);
    if any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) {
        texel.a = 0.0;
    }
    return vec4<f32>(texel.rgb, texel.a * clipped(in.position.xy, in.extra.x));
}
