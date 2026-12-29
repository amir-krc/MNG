// Liquid glass, bottom to top: the backdrop bent by a squircle rim (Snell's
// law, red and blue apart), frosted, toned by its own brightness, tinted, then
// lit by a light up and to the left that also answers from the far side.
// The optics and their strengths follow liquid-rust; see THIRD_PARTY.md.

@group(1) @binding(0) var backdrop: texture_2d<f32>;
@group(1) @binding(1) var backdrop_sampler: sampler;

// Points over which the pane curves down to its edge.
const DEPTH: f32 = 30.0;
// Refractive index, and how far red and blue differ from it.
const INDEX: f32 = 1.5;
const DISPERSION: f32 = 0.05;
// Sideways travel of a bent ray, as a share of the depth.
const REACH: f32 = 0.7;
const TOWARD_LIGHT = vec2<f32>(-0.5, -0.866);

fn look(point: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(backdrop, backdrop_sampler, point / globals.viewport, 0.0).rgb;
}

fn luma(color: vec3<f32>) -> f32 {
    return dot(color, vec3<f32>(0.2126, 0.7152, 0.0722));
}

// Slope of the rim (1 - (1 - t)^4)^(1/4): flat inside, upright at the edge.
fn slope(t: f32) -> f32 {
    let u = 1.0 - t;
    let cube = u * u * u;
    return cube * pow(max(1.0 - cube * u, 0.00001), -0.75);
}

// How far sideways a ray travels, per unit of depth, after entering the rim.
fn travel(tilt: f32, index: f32) -> f32 {
    return tan(tilt - asin(sin(tilt) / index));
}

@fragment
fn glass(in: Varying) -> @location(0) vec4<f32> {
    let point = in.position.xy;
    let distance = distance_to(point, in.rect, in.params.x);
    let coverage = clamp(0.5 - distance, 0.0, 1.0) * clipped(point, in.extra.x);
    if coverage <= 0.0 {
        discard;
    }
    let step = vec2<f32>(0.5, 0.0);
    let gradient = vec2<f32>(
        distance_to(point + step.xy, in.rect, in.params.x) - distance_to(point - step.xy, in.rect, in.params.x),
        distance_to(point + step.yx, in.rect, in.params.x) - distance_to(point - step.yx, in.rect, in.params.x),
    );
    let outward = gradient / max(length(gradient), 0.0001);
    let unit = globals.scale;
    let strength = clamp(in.params.z, 0.0, 1.0);

    // Bend what lies behind, pulling it in from further inside the pane.
    let depth = max(min(DEPTH * unit, min(in.rect.z, in.rect.w) * 0.5), 1.0);
    let t = clamp(-distance / depth, 0.0, 1.0);
    var color = look(point);
    if t < 1.0 && strength > 0.0 {
        let tilt = atan(slope(t));
        let reach = -outward * REACH * depth * strength;
        color = vec3<f32>(
            look(point + reach * travel(tilt, INDEX - DISPERSION)).r,
            look(point + reach * travel(tilt, INDEX)).g,
            look(point + reach * travel(tilt, INDEX + DISPERSION)).b,
        );
    }

    let tint = in.color;
    let chroma = max(tint.r, max(tint.g, tint.b)) - min(tint.r, min(tint.g, tint.b));
    if chroma > 0.25 {
        // Stained glass: its own hue, the backdrop's light and shade.
        let shaded = clamp(tint.rgb + vec3<f32>((luma(color) - 0.5) * 0.25), vec3<f32>(0.0), vec3<f32>(1.0));
        color = mix(color, shaded, tint.a);
    } else {
        // A touch more saturated, its contrast drawn toward the pane's tone.
        color = clamp(mix(vec3<f32>(luma(color)), color, 1.25), vec3<f32>(0.0), vec3<f32>(1.0));
        color = mix(color, tint.rgb, tint.a);
        color = color + (vec3<f32>(1.0) - color) * 0.02;
    }

    // The rim line takes the colour behind it, brightened.
    let facing = dot(outward, TOWARD_LIGHT);
    let near = 0.2 + 0.8 * pow(max(facing, 0.0), 2.0);
    let far = 0.2 + 0.2 * pow(max(-facing, 0.0), 2.0);
    let lit = select(far, near, facing > 0.0);
    let line = exp(distance / (0.45 * unit));
    let vivid = vec3<f32>(luma(color)) + (color - vec3<f32>(luma(color))) * 2.2;
    let shine = clamp(vivid * 1.45 + vec3<f32>(0.25), vec3<f32>(0.0), vec3<f32>(1.0));
    color = mix(color, shine, clamp(line * lit * 0.9, 0.0, 1.0));

    // A soft light gathered just inside the edge, on both lit sides.
    let inside = exp(distance / (6.0 * unit));
    let sides = pow(max(facing, 0.0), 2.0) + 0.6 * pow(max(-facing, 0.0), 2.0);
    color = color + vec3<f32>(0.11 * inside * sides);
    return vec4<f32>(clamp(color, vec3<f32>(0.0), vec3<f32>(1.0)), coverage);
}
