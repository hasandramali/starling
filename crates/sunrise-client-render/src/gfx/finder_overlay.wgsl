// A separate transparent line layer. Its composite writes RGB only: the world's HDR
// light marks in alpha pass through unchanged, and no world colour is sampled or clamped.
struct Params { projection: mat4x4<f32>, screen: vec4<f32>, flags: vec4<f32> }
@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var world_depth: texture_2d<f32>;
struct LineOut {
    @builtin(position) position: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) edge: f32,
}
@vertex fn line_vertex(@builtin(vertex_index) vertex: u32,
    @location(0) start: vec3<f32>, @location(1) end: vec3<f32>,
    @location(2) argb: vec4<f32>, @location(3) width: f32) -> LineOut {
    let a = params.projection * vec4(start, 1.0);
    let b = params.projection * vec4(end, 1.0);
    let difference = (b.xy / b.w - a.xy / a.w) * params.screen.xy;
    let direction = difference / max(length(difference), 0.00001);
    let side = select(-1.0, 1.0, vertex % 2u == 0u);
    let thickness = max(1.25, width * params.screen.x / params.screen.z);
    let offset = vec2(-direction.y, direction.x) * side * thickness / params.screen.xy;
    var clip = select(a, b, vertex >= 2u);
    clip = vec4(clip.xy + offset * clip.w, clip.zw);
    var out: LineOut;
    out.position = clip;
    out.color = argb.zyxw;
    out.edge = side;
    return out;
}
@fragment fn line_fragment(in: LineOut) -> @location(0) vec4<f32> {
    let uv = in.position.xy / params.screen.xy;
    let dims = textureDimensions(world_depth);
    let pixel = clamp(vec2<i32>(uv * vec2<f32>(dims)), vec2<i32>(0), vec2<i32>(dims) - 1);
    let depth = textureLoad(world_depth, pixel, 0).r;
    if params.flags.x < 0.5 && in.position.z + 0.00001 < depth { discard; }
    let coverage = 1.0 - smoothstep(1.0 - fwidth(in.edge), 1.0, abs(in.edge));
    var rgb = in.color.rgb;
    if params.flags.y > 0.5 { rgb = pow(rgb, vec3(2.2)); }
    return vec4(rgb, in.color.a * coverage);
}
