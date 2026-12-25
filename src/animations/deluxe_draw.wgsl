struct DrawParams {
    screen_metrics: vec4<f32>,
    grid: vec4<u32>,
    color: vec4<f32>,
};

struct CellBuffer {
    cells: array<u32>,
};

@group(0) @binding(0) var<uniform> draw: DrawParams;
@group(0) @binding(1) var<storage, read> output_buffer: CellBuffer;
@group(0) @binding(2) var glyph_atlas: texture_2d<f32>;
@group(0) @binding(3) var glyph_sampler: sampler;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec3<f32>,
    @location(2) @interpolate(flat) glyph_index: u32,
};

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(instance_index) instance_index: u32,
) -> VertexOutput {
    let corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0)
    );

    let width = draw.grid.x;
    let cell_x = instance_index % width;
    let cell_y = instance_index / width;
    let packed = output_buffer.cells[instance_index];
    let glyph_index = packed & 31u;
    let red = (packed >> 5u) & 255u;
    let green = (packed >> 13u) & 255u;
    let blue = (packed >> 21u) & 255u;
    let corner = corners[vertex_index];

    let local_px = (vec2<f32>(f32(cell_x), f32(cell_y)) + corner) * draw.screen_metrics.zw;
    let ndc = vec2<f32>(
        (local_px.x / max(draw.screen_metrics.x, 1.0)) * 2.0 - 1.0,
        1.0 - (local_px.y / max(draw.screen_metrics.y, 1.0)) * 2.0
    );

    let atlas_column = glyph_index % 5u;
    let atlas_row = glyph_index / 5u;
    let atlas_pixel = vec2<f32>(
        f32(atlas_column * 8u) + 1.5,
        f32(atlas_row * 12u) + 2.5
    ) + corner * vec2<f32>(4.0, 6.0);
    let atlas_uv = atlas_pixel / vec2<f32>(40.0, 60.0);

    var output: VertexOutput;
    output.position = vec4<f32>(ndc, 0.0, 1.0);
    output.uv = atlas_uv;
    output.color = vec3<f32>(f32(red), f32(green), f32(blue)) / 255.0;
    output.glyph_index = glyph_index;
    return output;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    let scene = u32(round(draw.color.y));
    let is_ascii_showcase = scene == 0u || scene == 2u;
    if input.glyph_index == 0u && !is_ascii_showcase {
        discard;
    }

    var coverage = 0.0;
    if input.glyph_index != 0u {
        coverage = textureSample(glyph_atlas, glyph_sampler, input.uv).r;
    }

    let srgb = clamp(input.color * draw.color.x, vec3<f32>(0.0), vec3<f32>(1.0));
    let linear = select(
        srgb / 12.92,
        pow((srgb + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4)),
        srgb > vec3<f32>(0.04045)
    );

    if is_ascii_showcase {
        // A subdued material tint sits behind the symbols, avoiding black
        // holes without replacing the ASCII glyphs with solid-block characters.
        let background_level = select(0.24, 0.26, scene == 2u);
        let glyph_level = select(0.82, 0.94, scene == 2u);
        let level = mix(background_level, glyph_level, coverage);
        return vec4<f32>(linear * level, 1.0);
    }

    if coverage < 0.5 {
        discard;
    }
    return vec4<f32>(linear, coverage);
}
