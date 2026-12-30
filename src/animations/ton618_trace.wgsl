struct TraceParams {
    size: vec4<u32>,
    camera: vec4<f32>,
    disk: vec4<f32>,
};

struct RaySample {
    flags: vec4<u32>,
    hit0: vec4<f32>,
    hit1: vec4<f32>,
};

struct RayBuffer {
    samples: array<RaySample>,
};

@group(0) @binding(0) var<uniform> params: TraceParams;
@group(0) @binding(1) var<storage, read_write> ray_buffer: RayBuffer;

const SAMPLE_OFFSETS: array<vec2<f32>, 24> = array<vec2<f32>, 24>(
    vec2<f32>(0.125, 0.0833333),
    vec2<f32>(0.375, 0.0833333),
    vec2<f32>(0.625, 0.0833333),
    vec2<f32>(0.875, 0.0833333),
    vec2<f32>(0.125, 0.2500000),
    vec2<f32>(0.375, 0.2500000),
    vec2<f32>(0.625, 0.2500000),
    vec2<f32>(0.875, 0.2500000),
    vec2<f32>(0.125, 0.4166667),
    vec2<f32>(0.375, 0.4166667),
    vec2<f32>(0.625, 0.4166667),
    vec2<f32>(0.875, 0.4166667),
    vec2<f32>(0.125, 0.5833333),
    vec2<f32>(0.375, 0.5833333),
    vec2<f32>(0.625, 0.5833333),
    vec2<f32>(0.875, 0.5833333),
    vec2<f32>(0.125, 0.7500000),
    vec2<f32>(0.375, 0.7500000),
    vec2<f32>(0.625, 0.7500000),
    vec2<f32>(0.875, 0.7500000),
    vec2<f32>(0.125, 0.9166667),
    vec2<f32>(0.375, 0.9166667),
    vec2<f32>(0.625, 0.9166667),
    vec2<f32>(0.875, 0.9166667),
);

const TAU: f32 = 6.28318530718;

fn make_disk_hit(
    qx: f32,
    qz: f32,
    radius: f32,
    vx: f32,
    vy: f32,
    vz: f32,
) -> vec4<f32> {
    let velocity_length = max(sqrt(vx * vx + vy * vy + vz * vz), 0.000001);
    let nx = vx / velocity_length;
    let nz = vz / velocity_length;
    let beta = sqrt(0.5 / max(radius - 1.0, 0.0001));
    let toward = -(qz * nx - qx * nz) / max(radius, 0.0001) * beta;
    let redshift = sqrt(max(1.0 - 1.0 / radius, 0.0));
    let lorentz = sqrt(max(1.0 - beta * beta, 0.0001));
    let g = redshift * lorentz / max(1.0 - toward, 0.05);
    let edge = min(
        1.0,
        (radius - params.disk.x) / 0.35,
    ) * min(
        1.0,
        (params.disk.y - radius) / 2.5,
    );
    let rim_offset = radius - (params.disk.x + 0.18);
    let inner_rim = exp(-(rim_offset * rim_offset) / 0.018);
    let glow = 2.1 * pow(params.disk.x / radius, 1.15)
        * pow(max(g, 0.0), 2.2) * edge * (1.0 + inner_rim * 0.62);
    let row = clamp((radius - params.disk.x) / max(params.disk.y - params.disk.x, 0.001), 0.0, 1.0);
    let phi = atan2(qz, qx);
    let omega = 3.2 * pow(radius, -1.5);
    return vec4<f32>(glow, row, phi, omega);
}

fn trace_ray(px: f32, py: f32) -> RaySample {
    var result: RaySample;
    result.flags = vec4<u32>(0u);
    result.hit0 = vec4<f32>(0.0);
    result.hit1 = vec4<f32>(0.0);

    let tilt = params.camera.x;
    let cam_distance = params.camera.y;
    let cell_aspect = max(params.camera.w, 0.25);
    let sin_tilt = sin(tilt);
    let cos_tilt = cos(tilt);

    var position = vec3<f32>(0.0, cam_distance * sin_tilt, -cam_distance * cos_tilt);
    var velocity = vec3<f32>(
        px / cam_distance,
        -sin_tilt + py / cam_distance * cos_tilt,
        cos_tilt + py / cam_distance * sin_tilt,
    );
    velocity = normalize(velocity);

    let angular_momentum = cross(position, velocity);
    let curvature = -1.5 * dot(angular_momentum, angular_momentum);
    var hit_count = 0u;
    var escaped = false;

    for (var step = 0u; step < params.size.w; step += 1u) {
        let radius_squared = dot(position, position);
        if radius_squared < 1.0 {
            break;
        }

        if radius_squared > cam_distance * cam_distance * 1.1 {
            escaped = true;
            break;
        }

        let radius = sqrt(radius_squared);
        let dt = min(0.8, 0.07 * radius);
        let acceleration = curvature / (radius_squared * radius_squared * radius) * dt;
        velocity += position * acceleration;
        let next_position = position + velocity * dt;

        if (position.y > 0.0) != (next_position.y > 0.0) {
            let denominator = position.y - next_position.y;
            if abs(denominator) > 0.000001 {
                let fraction = position.y / denominator;
                let qx = position.x + (next_position.x - position.x) * fraction;
                let qz = position.z + (next_position.z - position.z) * fraction;
                let disk_radius = length(vec2<f32>(qx, qz));

                if disk_radius > params.disk.x && disk_radius < params.disk.y {
                    let hit = make_disk_hit(qx, qz, disk_radius, velocity.x, velocity.y, velocity.z);
                    if hit_count == 0u {
                        result.hit0 = hit;
                    } else if hit_count == 1u {
                        result.hit1 = hit;
                    }
                    hit_count += 1u;
                }
            }
        }

        position = next_position;
    }

    result.flags.x = min(hit_count, 2u);
    result.flags.y = select(0u, 1u, escaped);
    return result;
}

@compute @workgroup_size(8, 8, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let width = params.size.x;
    let height = params.size.y;
    let sample_count = params.size.z;
    if id.x >= width || id.y >= height {
        return;
    }

    let unit = max(
        21.5 / max(f32(width), 1.0),
        12.5 * max(params.camera.w, 0.25) / max(f32(height), 1.0),
    );

    for (var sample_index = 0u; sample_index < sample_count; sample_index += 1u) {
        let offset = SAMPLE_OFFSETS[sample_index];
        let px = (f32(id.x) + offset.x - f32(width) * 0.5) * unit;
        let py = (f32(height) * 0.5 - (f32(id.y) + offset.y)) * unit / max(params.camera.w, 0.25);
        let sample = trace_ray(px, py);
        let index = (id.y * width + id.x) * sample_count + sample_index;
        ray_buffer.samples[index] = sample;
    }
}
