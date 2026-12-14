struct ParticlePosition {
    position: vec2<f32>,
}

@group(0)@binding(0)
var<uniform> particle: ParticlePosition;

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> @builtin(position) vec4<f32> {
    var positions = array<vec2<f32>, 6>(
        vec2<f32>(-0.025, -0.025),
        vec2<f32>(0.025, -0.025),
        vec2<f32>(0.025, 0.025),

        vec2<f32>(-0.025, -0.025),
        vec2<f32>(0.025, 0.025),
        vec2<f32>(-0.025, 0.025),
    );
    return vec4<f32>(positions[vertex_index] + particle.position, 0.0, 1.0);

}

@fragment
fn fs_main() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}
