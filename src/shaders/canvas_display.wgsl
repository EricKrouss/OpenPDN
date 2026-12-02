// Presentation only: the layer composite remains immutable across mask edits.
struct Params { width: u32, height: u32, layers: u32, outline: u32 }
@group(0) @binding(0) var<storage, read> pixels: array<u32>;
@group(0) @binding(1) var<uniform> params: Params;
@group(0) @binding(2) var<storage, read> selection: array<u32>;
@group(0) @binding(3) var display: texture_storage_2d<rgba8unorm, write>;

fn selected(at: vec2<i32>) -> bool {
    if any(at < vec2(0)) || at.x >= i32(params.width) || at.y >= i32(params.height) { return false; }
    let i = u32(at.y) * params.width + u32(at.x);
    return (selection[i / 32u] & (1u << (i % 32u))) != 0u;
}
@compute @workgroup_size(16,16)
fn main(@builtin(global_invocation_id) pos: vec3<u32>) {
    if pos.x >= params.width || pos.y >= params.height { return; }
    let packed = pixels[pos.y * params.width + pos.x];
    let color = vec3(packed & 255u, (packed >> 8u) & 255u, (packed >> 16u) & 255u);
    let alpha = packed >> 24u;
    let checker = select(205u,238u,((pos.x/8u+pos.y/8u)%2u)==0u);
    // The existing integer Normal blend over an opaque checker simplifies to
    // this expression, including its floor rounding and hidden-RGB behavior.
    var visible = vec4((vec3(checker) * (255u-alpha) + color * alpha) / 255u, 255u);
    let at = vec2<i32>(pos.xy);
    if selected(at) && (!selected(at-vec2(1,0)) || !selected(at+vec2(1,0)) || !selected(at-vec2(0,1)) || !selected(at+vec2(0,1))) {
        let stripe = select(0u,255u,((pos.x+pos.y)/4u)%2u==0u);
        visible = vec4(stripe,stripe,stripe,255u);
    }
    textureStore(display,vec2<i32>(pos.xy),vec4<f32>(visible)/255.0);
}
