//! Scene lights on VDB Volumes in the Advanced viewport (Use Scene
//! Lights, volume.rs in the core). The ray marcher (volume_gpu.rs) reads
//! the view's own light table and shadow maps (viewport_lighting.wgsl,
//! gpu/advanced_shadows.rs), so smoke takes the lights' colour,
//! intensity, falloff, cones and IES profiles, and the meshes' shadows,
//! as the surfaces do. Final renders light volumes with the scene's
//! lights as well (Cycles); the item's own light stays for views without
//! scene lights.
//!
//! Each volume takes its `MOST_LIGHTS` brightest lights (`pick`). Its
//! light grid (volume_light.rs) keeps the smoke's transmittance toward
//! each in one channel, so the march still reads its own shadow with one
//! lookup per sample, and the grid is made again only when a light or
//! the volume moves.
use super::viewport_lighting::{Kind, Light};
use crate::item_kinds_gpu::SceneLights;
use egui_wgpu::wgpu::{self, util::DeviceExt};
use glam::{DMat4, DVec3};

/// Most scene lights one volume takes: one per light grid channel.
pub(crate) const MOST_LIGHTS: usize = 4;

/// The volume uniform's rows for its scene lights: (count, 0, 0, 0), the
/// lights' places in the table, and one box-space row per light.
pub(crate) const ROWS: usize = 2 + MOST_LIGHTS;

/// The lights of `lights` that light a volume centred at `centre`
/// (world), brightest there first. The headlight is left out: it follows
/// the camera, so the smoke's shadows would be made again every frame of
/// an orbit.
pub(crate) fn pick(lights: &[Light], centre: DVec3) -> Vec<usize> {
    let mut scored: Vec<(usize, f32)> = lights
        .iter()
        .enumerate()
        .filter(|(_, light)| light.scene)
        .map(|(i, light)| (i, strength_at(light, centre.as_vec3())))
        .filter(|(_, s)| *s > 0.0 && s.is_finite())
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    scored
        .into_iter()
        .take(MOST_LIGHTS)
        .map(|(i, _)| i)
        .collect()
}

/// How bright `light` is at `p`: its radiance through its distance
/// falloff (as `viewport_light_ray`). Cones and shadows are left to the
/// shader, since part of the box may be in the light when its centre
/// isn't.
fn strength_at(light: &Light, p: glam::Vec3) -> f32 {
    let radiance = glam::Vec3::from_array(light.rows[2][..3].try_into().unwrap());
    if light.kind() == Kind::Directional {
        return radiance.max_element();
    }
    let d2 = light.origin().distance_squared(p).max(1e-8);
    radiance.max_element() * d2.powf(-0.5 * light.rows[1][3])
}

/// The volume uniform's scene light rows (`ROWS` of them): nothing when
/// the volume or view uses no scene lights, so the item's own light
/// shades it.
pub(crate) fn rows(
    lights: Option<&SceneLights<'_>>,
    on: bool,
    box_to_world: DMat4,
    dims: DVec3,
) -> Vec<f32> {
    rows_for(lights.map_or(&[], |l| l.lights), on, box_to_world, dims)
}

fn rows_for(lights: &[Light], on: bool, box_to_world: DMat4, dims: DVec3) -> Vec<f32> {
    let mut rows = [[0.0f32; 4]; ROWS];
    rows[1] = [-1.0; 4];
    let world_to_box = box_to_world.inverse();
    if !on || !world_to_box.is_finite() {
        return rows.concat();
    }
    let centre = box_to_world.transform_point3(dims * 0.5);
    let picked = pick(lights, centre);
    rows[0][0] = picked.len() as f32;
    for (k, &i) in picked.iter().enumerate() {
        let light = &lights[i];
        rows[1][k] = i as f32;
        rows[2 + k] = if light.kind() == Kind::Directional {
            let toward = world_to_box
                .transform_vector3(-light.facing().as_dvec3())
                .normalize_or(DVec3::Y);
            [toward.x as f32, toward.y as f32, toward.z as f32, 0.0]
        } else {
            let at = world_to_box.transform_point3(light.origin().as_dvec3());
            [at.x as f32, at.y as f32, at.z as f32, 1.0]
        };
    }
    rows.concat()
}

/// The ray marcher's second bind group: the light table, the shadow
/// maps and their compare sampler, as the surfaces bind them.
pub(crate) fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let fragment = wgpu::ShaderStages::FRAGMENT;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("Operandi VDB scene lights"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: fragment,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: fragment,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2Array,
                    multisampled: false,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: fragment,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                count: None,
            },
        ],
    })
}

/// What a view without scene lights binds: an empty table (no lights,
/// so no shadow map is read).
pub(crate) struct NoLights {
    table: wgpu::Buffer,
    shadow_map: wgpu::TextureView,
    compare: wgpu::Sampler,
}

impl NoLights {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let table = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Operandi VDB no scene lights"),
            contents: &[0u8; 16],
            usage: wgpu::BufferUsages::STORAGE,
        });
        let shadow_map = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Operandi VDB no shadow map"),
                size: wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                ..Default::default()
            });
        let compare = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("Operandi VDB no shadow compare"),
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        Self {
            table,
            shadow_map,
            compare,
        }
    }

    /// The view's bind group: its lights, or none.
    pub(crate) fn group(
        &self,
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        lights: Option<&SceneLights<'_>>,
    ) -> wgpu::BindGroup {
        let (table, shadow_map, compare) = match lights {
            Some(l) => (l.table, l.shadow_map, l.compare),
            None => (&self.table, &self.shadow_map, &self.compare),
        };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Operandi VDB scene lights"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: table.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(shadow_map),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(compare),
                },
            ],
        })
    }
}

/// The ray marcher's scene lighting, added to its shader (volume_gpu.rs).
/// The light and shadow lookups follow viewport_lighting.wgsl's, with
/// three differences: smoke has no surface, so there is no normal offset
/// and no angle to the light; one filtered shadow compare per sample is
/// enough for something this soft; and smoke beyond the maps' depth (they
/// are fitted to the meshes, not the volumes) is shadowed by what lies
/// in front of it.
pub(crate) const SHADER: &str = r#"
@group(1) @binding(0) var<storage, read> viewport_lights: array<vec4<f32>>;
@group(1) @binding(1) var shadow_map: texture_depth_2d_array;
@group(1) @binding(2) var shadow_cmp: sampler_comparison;

fn shadow_record(layer: u32) -> u32 {
  return 1u + 6u * u32(viewport_lights[0].x) + 5u * layer;
}

fn volume_shadow_texel(layer: u32, p: vec3<f32>) -> f32 {
  let i = shadow_record(layer);
  let m = mat4x4<f32>(viewport_lights[i], viewport_lights[i+1u], viewport_lights[i+2u], viewport_lights[i+3u]);
  let clip = m * vec4<f32>(p, 1.0);
  if (clip.w <= 0.0) { return 1.0; }
  let q = clip.xyz / clip.w;
  let uv = vec2<f32>(q.x * 0.5 + 0.5, 0.5 - q.y * 0.5);
  if (any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) || q.z < 0.0) { return 1.0; }
  // The maps reach only as deep as the meshes do: smoke past them all is
  // in shadow wherever any of them is in the way.
  return textureSampleCompareLevel(shadow_map, shadow_cmp, uv, i32(layer), min(q.z, 1.0));
}

fn cube_face(d: vec3<f32>) -> u32 {
  let a = abs(d);
  if (a.x >= max(a.y, a.z)) { return select(0u, 1u, d.x < 0.0); }
  if (a.y >= a.z) { return select(2u, 3u, d.y < 0.0); }
  return select(4u, 5u, d.z < 0.0);
}

// How much of a light the meshes let through to world point `p`.
fn volume_light_visibility(origin: vec4<f32>, maps: vec2<f32>, p: vec3<f32>) -> f32 {
  let first = u32(maps.x);
  let count = u32(maps.y);
  if (count == 0u) { return 1.0; }
  if (count == 1u) { return volume_shadow_texel(first, p); }
  if (origin.w > 0.5) { return volume_shadow_texel(first + cube_face(p - origin.xyz), p); }
  let depth = dot(p - cam.eye.xyz, cam.forward.xyz);
  for (var i = 0u; i + 1u < count; i++) {
    let layer = first + i;
    if (depth <= viewport_lights[shadow_record(layer) + 4u].x) { return volume_shadow_texel(layer, p); }
  }
  return volume_shadow_texel(first + count - 1u, p);
}

fn ies_entry(at: u32, k: u32) -> f32 {
  return viewport_lights[at + 1u + k / 4u][k % 4u];
}

fn viewport_ies(at: u32, d: vec3<f32>, down: vec3<f32>, x: vec3<f32>) -> f32 {
  let counts = viewport_lights[at].xy;
  let nv = u32(counts.x);
  let nh = max(u32(counts.y), 1u);
  let y = cross(-down, x);
  let v = acos(clamp(dot(d, down), -1.0, 1.0)) * (f32(nv - 1u) / 3.141592654);
  let v0 = min(u32(v), nv - 2u);
  let tv = clamp(v - f32(v0), 0.0, 1.0);
  let turn = atan2(dot(d, x), dot(d, y)) / 6.283185307 + 0.5;
  let h = (turn - floor(turn)) * f32(nh);
  let h0 = min(u32(h), nh - 1u);
  let h1 = (h0 + 1u) % nh;
  let th = h - f32(h0);
  let a = mix(ies_entry(at, h0 * nv + v0), ies_entry(at, h0 * nv + v0 + 1u), tv);
  let b = mix(ies_entry(at, h1 * nv + v0), ies_entry(at, h1 * nv + v0 + 1u), tv);
  return mix(a, b, th);
}

// Light record `i`'s share at world point `p`, from its centre: its
// falloff, cone, IES profile and emitter size, as viewport_light_ray.
fn volume_light_share(i: u32, p: vec3<f32>) -> f32 {
  let origin = viewport_lights[i];
  let facing = viewport_lights[i+1u];
  let colour = viewport_lights[i+2u];
  let u = viewport_lights[i+3u];
  let w = viewport_lights[i+4u];
  if (origin.w == 0.0) { return 1.0; }
  let delta = origin.xyz - p;
  let d2 = dot(delta, delta);
  if (d2 <= 1e-8) { return 0.0; }
  let l = delta * inverseSqrt(d2);
  var share = pow(d2, -0.5 * facing.w);
  let cosine = -dot(l, facing.xyz);
  if (origin.w == 2.0) {
    if (cosine <= colour.w) { return 0.0; }
    if (u.w > colour.w) { share *= smoothstep(colour.w, u.w, cosine); }
  }
  if (origin.w <= 2.0 && w.w > 0.5) {
    share *= viewport_ies(u32(w.w), -l, facing.xyz, w.xyz);
  }
  if (origin.w == 3.0) {
    let area = 4.0 * length(cross(u.xyz, w.xyz)) * select(1.0, 0.785398163, w.w > 0.5);
    share *= area * max(cosine, 0.0);
  }
  if (origin.w == 4.0) {
    let projected = length(cross(normalize(u.xyz + vec3<f32>(1e-12)), l));
    share *= 4.0 * length(cross(u.xyz, w.xyz)) * projected;
  }
  return share;
}

// The volume's scene lights at world point `p`, each through the smoke
// (`through`: its light grid channel) and past the meshes' shadows.
fn scene_light_at(p: vec3<f32>, through: vec4<f32>) -> vec3<f32> {
  var sum = vec3<f32>(0.0);
  let table = u32(viewport_lights[0].x);
  for (var k = 0u; k < u32(vol.scene.x); k++) {
    let j = u32(vol.scene_index[k]);
    if (j >= table || through[k] <= 0.0) { continue; }
    let i = 1u + 6u * j;
    let share = volume_light_share(i, p);
    if (share <= 0.0) { continue; }
    let seen = volume_light_visibility(viewport_lights[i], viewport_lights[i+5u].zw, p);
    sum += viewport_lights[i+2u].rgb * (share * through[k] * seen);
  }
  return sum;
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn light(kind: f32, origin: [f32; 3], radiance: f32, falloff: f32, scene: bool) -> Light {
        Light {
            rows: [
                [origin[0], origin[1], origin[2], kind],
                [0.0, -1.0, 0.0, falloff],
                [radiance, radiance, radiance, -1.0],
                [0.0; 4],
                [0.0; 4],
                [1.0, 1.0, 0.0, 0.0],
            ],
            casts: true,
            scene,
            profile: None,
        }
    }

    #[test]
    fn a_volume_takes_its_brightest_scene_lights_and_not_the_headlight() {
        let lights = vec![
            light(0.0, [0.0; 3], 5.0, 0.0, false),
            // Far and squared falloff: 4 / 100.
            light(1.0, [10.0, 0.0, 0.0], 4.0, 2.0, true),
            light(0.0, [0.0; 3], 1.0, 0.0, true),
            light(1.0, [1.0, 0.0, 0.0], 2.0, 2.0, true),
            light(1.0, [0.0, 2.0, 0.0], 3.0, 1.0, true),
            light(1.0, [0.0, 0.0, 3.0], 0.0, 0.0, true),
            light(2.0, [0.0, 0.0, 9.0], 1.0, 2.0, true),
        ];
        assert_eq!(pick(&lights, DVec3::ZERO), vec![3, 4, 2, 1]);
    }

    #[test]
    fn rows_put_each_light_in_the_boxs_own_space() {
        // A box 10 voxels to the metre, its corner at x = 2.
        let box_to_world = DMat4::from_translation(DVec3::new(2.0, 0.0, 0.0))
            * DMat4::from_scale(DVec3::splat(0.1));
        let lights = vec![
            light(0.0, [0.0; 3], 1.0, 0.0, true),
            light(1.0, [3.0, 1.0, 0.0], 1.0, 0.0, true),
        ];
        let rows = rows_for(&lights, true, box_to_world, DVec3::splat(10.0));
        assert_eq!(rows[0], 2.0);
        assert_eq!(&rows[4..6], &[0.0, 1.0]);
        // Toward the directional light: up (it faces down).
        assert_eq!(&rows[8..12], &[0.0, 1.0, 0.0, 0.0]);
        let at = &rows[12..16];
        assert!((at[0] - 10.0).abs() < 1e-4 && (at[1] - 10.0).abs() < 1e-4 && at[3] == 1.0);
        // Unused slots stay empty.
        assert_eq!(&rows[16..], &[0.0; 8]);
        // Off, or no lights: the item's own light.
        assert_eq!(rows_for(&lights, false, box_to_world, DVec3::ONE)[0], 0.0);
        assert_eq!(rows_for(&[], true, box_to_world, DVec3::ONE)[0], 0.0);
    }
}
