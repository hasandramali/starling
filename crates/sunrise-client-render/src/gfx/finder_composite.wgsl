@group(0) @binding(0) var layer: texture_2d<f32>;
@group(0) @binding(1) var linear_sampler: sampler;
struct BlitOut { @builtin(position) position: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn blit_vertex(@builtin(vertex_index) vertex: u32) -> BlitOut {
    let uv = vec2(f32((vertex << 1u) & 2u), f32(vertex & 2u));
    var out: BlitOut;
    out.position = vec4(uv * vec2(2.0, -2.0) + vec2(-1.0, 1.0), 0.0, 1.0);
    out.uv = uv;
    return out;
}
@fragment fn blit_fragment(in: BlitOut) -> @location(0) vec4<f32> {
    return textureSample(layer, linear_sampler, in.uv);
}
