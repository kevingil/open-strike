#import bevy_ui::ui_vertex_output::UiVertexOutput

@group(1) @binding(0) var<uniform> animation: vec4<f32>;

fn hash(p: vec3<f32>) -> f32 {
    return fract(sin(dot(p, vec3<f32>(127.1, 311.7, 74.7))) * 43758.5453);
}

fn noise(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let blend = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let lower = mix(
        mix(hash(cell), hash(cell + vec3<f32>(1.0, 0.0, 0.0)), blend.x),
        mix(hash(cell + vec3<f32>(0.0, 1.0, 0.0)), hash(cell + vec3<f32>(1.0, 1.0, 0.0)), blend.x),
        blend.y,
    );
    let upper = mix(
        mix(hash(cell + vec3<f32>(0.0, 0.0, 1.0)), hash(cell + vec3<f32>(1.0, 0.0, 1.0)), blend.x),
        mix(hash(cell + vec3<f32>(0.0, 1.0, 1.0)), hash(cell + vec3<f32>(1.0, 1.0, 1.0)), blend.x),
        blend.y,
    );
    return mix(lower, upper, blend.z);
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let time = animation.x;
    let hover = animation.y;
    let pressed = animation.z;
    let aspect = in.size.x / max(in.size.y, 1.0);
    // Evolving noise changes the contour shapes as they travel. Independent time
    // scales and curved drift keep the motion varied, continuous and free of jumps.
    let p = vec2<f32>(in.uv.x * aspect, in.uv.y) * 2.0
        + vec2<f32>(time * 0.24 + 0.35 * sin(time * 0.71), time * 0.1 + 0.25 * cos(time * 0.53));
    let terrain = noise(vec3<f32>(p * 0.75, time * 0.32))
        + 0.42 * noise(vec3<f32>(p * 1.45 + vec2<f32>(14.0, 9.0), -time * 0.43));
    let elevation = terrain * 18.0;
    let distance_to_line = abs(fract(elevation + 0.5) - 0.5);
    let line_width = max(fwidth(elevation), 0.001);
    let contour = 1.0 - smoothstep(line_width * 0.35, line_width * 1.25, distance_to_line);

    let glow = 0.5 + 0.5 * sin(p.x * 0.65 - p.y * 0.45 + time * 0.22);
    var color = mix(vec3<f32>(0.94, 0.054, 0.032), vec3<f32>(1.0, 0.13, 0.06), glow);
    color += contour * vec3<f32>(0.055, 0.034, 0.016);
    let x = in.uv.x + in.uv.y * 0.08;
    let sweep = 1.0 - smoothstep(0.0, 0.14, abs(x - (1.45 * hover - 0.18)));
    color += vec3<f32>(0.02, 0.14, 0.1) * (hover + sweep);
    let cut = min(in.uv.x * aspect + in.uv.y, (1.0 - in.uv.x) * aspect + 1.0 - in.uv.y);
    let mask = smoothstep(0.14, 0.17, cut);
    return vec4<f32>(color * (1.0 - pressed * 0.35), mask);
}
