// Liquid glass, modelled as a flat slab with a rounded bevel along its edge.
// Rays entering the bevel bend by Snell's law, so the backdrop is squeezed
// toward the rim; a thin lit line and a soft glow give the edge its shape.

@group(1) @binding(0) var backdrop: texture_2d<f32>;
@group(1) @binding(1) var backdrop_sampler: sampler;

const BEVEL: f32 = 34.0;
const INDEX: f32 = 1.8;

fn look(point: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(backdrop, backdrop_sampler, point / globals.viewport, 0.0).rgb;
}

@fragment
fn glass(in: Varying) -> @location(0) vec4<f32> {
    let point = in.position.xy;
    let distance = distance_to(point, in.rect, in.params.x);
    let coverage = clamp(0.5 - distance, 0.0, 1.0) * clipped(point, in.extra.x);
    if coverage <= 0.0 {
        discard;
    }
    // Outward direction of the nearest edge.
    let step = vec2<f32>(0.5, 0.0);
    let slope = vec2<f32>(
        distance_to(point + step.xy, in.rect, in.params.x) - distance_to(point - step.xy, in.rect, in.params.x),
        distance_to(point + step.yx, in.rect, in.params.x) - distance_to(point - step.yx, in.rect, in.params.x),
    );
    let outward = slope / max(length(slope), 0.0001);

    let bevel = min(BEVEL * globals.scale, min(in.rect.z, in.rect.w) * 0.5);
    let edge = clamp(1.0 + distance / max(bevel, 1.0), 0.0, 0.985);
    let entering = asin(edge);
    let bent = asin(edge / INDEX);
    let strength = clamp(in.params.z, 0.0, 1.0);
    let shift = outward * tan(entering - bent) * bevel * strength;
    // The pane also magnifies a little, like a lens.
    let middle = in.rect.xy + in.rect.zw * 0.5;
    let lens = (point - middle) * 0.04 * strength;
    let source = point - shift - lens;

    // Red and blue bend differently, which fringes the rim.
    let spread = shift * 0.14 * edge;
    var color = vec3<f32>(look(source + spread).r, look(source).g, look(source - spread).b);
    let gray = dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
    color = clamp(mix(vec3<f32>(gray), color, 1.6) * 1.04, vec3<f32>(0.0), vec3<f32>(1.0));
    color = mix(color, in.color.rgb, in.color.a);

    // Lit from the top left, with the answering glint at the bottom right.
    let toward_light = vec2<f32>(-0.6, -0.8);
    let facing = pow(abs(dot(outward, toward_light)), 3.0);
    let half_line = 0.7 * globals.scale;
    let line = clamp(half_line + 0.5 - abs(distance + half_line), 0.0, 1.0);
    let glow = exp(distance / (7.0 * globals.scale));
    let sheen = max(0.0, 1.0 - (point.y - in.rect.y) / max(in.rect.w * 0.5, 1.0));
    let light = line * (0.18 + 0.75 * facing) + glow * (0.04 + 0.22 * facing) + sheen * sheen * 0.06;
    color = mix(color, vec3<f32>(1.0), clamp(light, 0.0, 1.0));
    return vec4<f32>(color, coverage);
}
