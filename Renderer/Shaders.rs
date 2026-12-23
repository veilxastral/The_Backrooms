//! GLES 3.0 (#version 300 es) shader sources, compiler, and uniform location caches.
//! Features 3-step tangent-space parallax relief mapping, GGX Cook-Torrance PBR,
//! hemisphere GI bounce, dual-layer wet Fresnel puddle clearcoat, AgX-inspired filmic
//! tone mapping, open-sky dome shader, and GPU billboard atmospheric particles.

use glow::HasContext;

pub const SCENE_VS: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec3 a_tangent;
layout(location = 4) in vec4 a_color_ao;

uniform mat4 u_view_proj;
uniform mat4 u_model;
uniform mat3 u_normal_mat;
uniform vec2 u_uv_scale;
uniform vec2 u_uv_offset;

out vec3 v_world_pos;
out vec3 v_normal;
out vec2 v_uv;
out vec3 v_tangent;
out vec4 v_color_ao;

void main() {
    vec4 wp = u_model * vec4(a_pos, 1.0);
    v_world_pos = wp.xyz;
    v_normal = normalize(u_normal_mat * a_normal);
    v_tangent = u_normal_mat * a_tangent;
    v_uv = a_uv * u_uv_scale + u_uv_offset;
    v_color_ao = a_color_ao;
    gl_Position = u_view_proj * wp;
}
"#;

pub const SCENE_FS: &str = r#"#version 300 es
precision highp float;

in vec3 v_world_pos;
in vec3 v_normal;
in vec2 v_uv;
in vec3 v_tangent;
in vec4 v_color_ao;

out vec4 frag_color;

uniform sampler2D u_albedo;
uniform sampler2D u_normal;
uniform sampler2D u_orm;

uniform vec3 u_cam_pos;
uniform float u_time;

uniform vec3 u_fog_color;
uniform float u_fog_density;
uniform vec3 u_ambient_color;

uniform vec3 u_tint;
uniform vec3 u_emissive_color;
uniform float u_emissive_strength;
uniform float u_alpha;
uniform float u_use_vertex_color;
uniform float u_roughness_override;
uniform float u_metalness_override;
uniform float u_unlit;
uniform float u_is_pool_tile;
uniform float u_is_wet_floor;
uniform float u_normal_strength;
uniform float u_apply_tonemap;
uniform float u_exposure;

// Optional v2.0 uniforms (zero-initialized defaults preserve full backward compatibility)
uniform vec3 u_sky_tint;
uniform vec4 u_tint_override;    // rgb = target color, a = luminance-preserving recolor blend
uniform float u_parallax_strength;
uniform float u_is_outdoor;

// Flashlight spotlight
uniform vec3 u_flash_pos;
uniform vec3 u_flash_dir;
uniform vec3 u_flash_color;
uniform float u_flash_intensity;

// Up to 8 nearest dynamic ceiling / street / strobe fixtures
uniform int u_num_lights;
uniform vec4 u_light_pos[8];   // xyz = pos, w = radius
uniform vec4 u_light_color[8]; // rgb = color * intensity, w = downward bias

// Up to 4 nearest dynamic glowstick flares / objective beacons
uniform int u_num_flares;
uniform vec4 u_flare_pos[4];   // xyz = pos, w = radius
uniform vec4 u_flare_color[4]; // rgb = color * intensity

// Analytical AgX-inspired punchy filmic tone map returning linear [0, 1]
vec3 agx_default_contrast_approx(vec3 x) {
    vec3 x2 = x * x;
    vec3 x4 = x2 * x2;
    return 15.5 * x4 * x2
         - 40.14 * x4 * x
         + 31.96 * x4
         - 6.868 * x2 * x
         + 0.4298 * x2
         + 0.1191 * x
         - 0.00232;
}

vec3 agx_tonemap(vec3 val) {
    val = max(val, vec3(0.0));
    const mat3 agx_mat = mat3(
        0.842479062253094, 0.0423282422610123, 0.0423756549057051,
        0.0784335999999992, 0.878468636469772, 0.0784336,
        0.0792237451477643, 0.0791661274605434, 0.879142973793104
    );
    const mat3 agx_mat_inv = mat3(
        1.19687900512017, -0.0528968517574562, -0.0529716355144438,
        -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
        -0.0990297440797205, -0.0989611768448433, 1.15107367264116
    );
    val = agx_mat * val;
    val = clamp(log2(max(val, vec3(1e-6))), -12.47393, 4.026069);
    val = (val + 12.47393) / 16.5;
    val = clamp(agx_default_contrast_approx(val), 0.0, 1.0);
    val = max(agx_mat_inv * val, vec3(0.0));
    val = pow(val, vec3(2.2));
    float luma = dot(val, vec3(0.2126, 0.7152, 0.0722));
    val = mix(vec3(luma), val, 1.15);
    return clamp(val, 0.0, 1.0);
}

// Procedural dual-layer shimmering caustics for Poolrooms submerged ceramic tiles
float caustic_pattern(vec2 p, float t) {
    vec2 a = p * 1.15 + vec2(t * 0.22, -t * 0.16);
    vec2 b = p * 1.48 + vec2(-t * 0.18, t * 0.25);
    float wa = sin(a.x * 2.1 + sin(a.y * 1.9 + t * 0.7)) * cos(a.y * 2.3 + cos(a.x * 1.7 - t * 0.5));
    float wb = sin(b.x * 2.6 - cos(b.y * 2.1 - t * 0.8)) * cos(b.y * 2.0 + sin(b.x * 2.4 + t * 0.6));
    float c = abs(wa + wb) * 0.5;
    c = 1.0 - smoothstep(0.0, 0.42, c);
    return c * c;
}

float hash31(vec3 p) {
    p = fract(p * 0.1031);
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

vec3 fresnel_schlick(float cos_theta, vec3 f0) {
    return f0 + (1.0 - f0) * pow(clamp(1.0 - cos_theta, 0.0, 1.0), 5.0);
}

vec3 ggx_brdf(vec3 N, vec3 V, vec3 L, vec3 albedo, float rough, float metal) {
    float n_dot_l = max(dot(N, L), 0.0);
    if (n_dot_l <= 0.0) {
        return vec3(0.0);
    }
    float n_dot_v = max(dot(N, V), 0.001);
    vec3 H = normalize(V + L);
    float n_dot_h = max(dot(N, H), 0.0);
    float v_dot_h = max(dot(V, H), 0.0);

    float a = max(rough * rough, 0.022);
    float a2 = a * a;
    float denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    float D = a2 / (3.14159265 * denom * denom + 1e-5);

    float k = (rough + 1.0);
    k = (k * k) * 0.125;
    float g1 = n_dot_l / (n_dot_l * (1.0 - k) + k);
    float g2 = n_dot_v / (n_dot_v * (1.0 - k) + k);
    float G = g1 * g2;

    vec3 f0 = mix(vec3(0.04), albedo, metal);
    vec3 F = fresnel_schlick(v_dot_h, f0);
    // Subtle multi-bounce energy compensation for rough dielectrics / metals
    vec3 spec = (D * G * F) / max(4.0 * n_dot_l * n_dot_v, 0.001);
    spec *= mix(1.0 + rough * 0.14, 1.0, 1.0 - metal * 0.45);
    vec3 kd = (vec3(1.0) - F) * (1.0 - metal);
    return (kd * albedo * 0.31830988 + spec) * n_dot_l;
}

// Lightweight clearcoat specular lobe for dual-layer wet puddle & glossy wax reflections
float clearcoat_spec(vec3 N, vec3 V, vec3 L, float coat_rough) {
    float n_dot_l = max(dot(N, L), 0.0);
    if (n_dot_l <= 0.0) {
        return 0.0;
    }
    vec3 H = normalize(V + L);
    float n_dot_h = max(dot(N, H), 0.0);
    float a = max(coat_rough * coat_rough, 0.006);
    float a2 = a * a;
    float denom = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    float D = a2 / (3.14159265 * denom * denom + 1e-5);
    float F = 0.04 + 0.96 * pow(clamp(1.0 - max(dot(V, H), 0.0), 0.0, 1.0), 5.0);
    return min(D * F * 0.25, 6.0) * n_dot_l;
}

void main() {
    vec3 to_cam = u_cam_pos - v_world_pos;
    float dist = length(to_cam);
    vec3 V = to_cam / max(dist, 0.0001);

    // Build orthonormalized tangent-space basis upfront so parallax can share it
    vec3 Ng = normalize(v_normal);
    vec3 T = vec3(1.0, 0.0, 0.0);
    vec3 B = vec3(0.0, 1.0, 0.0);
    bool has_tbn = false;
    float tlen = length(v_tangent);
    if (tlen > 0.001) {
        T = v_tangent / tlen;
        T = T - Ng * dot(Ng, T);
        float rtlen = length(T);
        if (rtlen > 0.001) {
            T /= rtlen;
            B = cross(Ng, T);
            has_tbn = true;
        }
    }

    // Distance-adaptive 3-step Steep Parallax / Relief Bump Offset using normal.a height
    vec2 uv = v_uv;
    vec2 duv_dx = dFdx(v_uv);
    vec2 duv_dy = dFdy(v_uv);
    if (has_tbn && u_unlit < 0.5 && u_parallax_strength > 0.0005 && dist < 20.0) {
        float fade = 1.0 - smoothstep(10.0, 20.0, dist);
        float p_scale = min(u_parallax_strength, 0.036) * fade;
        vec3 v_ts = vec3(dot(V, T), dot(V, B), max(dot(V, Ng), 0.30));
        vec2 p_dir = (v_ts.xy / v_ts.z) * p_scale;
        // Guard extreme grazing step magnitude
        float pl = length(p_dir);
        if (pl > 0.055) {
            p_dir *= 0.055 / pl;
        }
        vec2 step_uv = p_dir * 0.333333;
        vec2 cur_uv = uv;
        float layer_d = 0.0;
        float cur_h = 1.0 - textureGrad(u_normal, cur_uv, duv_dx, duv_dy).a;
        vec2 prev_uv = cur_uv;
        float prev_diff = cur_h;
        for (int s = 0; s < 3; s++) {
            if (cur_h <= layer_d) break;
            prev_uv = cur_uv;
            prev_diff = cur_h - layer_d;
            cur_uv -= step_uv;
            layer_d += 0.333333;
            cur_h = 1.0 - textureGrad(u_normal, cur_uv, duv_dx, duv_dy).a;
        }
        float after_diff = cur_h - layer_d;
        float denom = prev_diff - after_diff;
        float w = abs(denom) > 1e-4 ? clamp(prev_diff / denom, 0.0, 1.0) : 0.0;
        uv = mix(prev_uv, cur_uv, w);
    }

    vec4 tex_a = textureGrad(u_albedo, uv, duv_dx, duv_dy);
    vec3 base_srgb = tex_a.rgb * u_tint;
    if (u_tint_override.a > 0.001) {
        float tex_luma = dot(tex_a.rgb, vec3(0.299, 0.587, 0.114));
        vec3 recolored = u_tint_override.rgb * (tex_luma * 1.65 + 0.05);
        base_srgb = mix(base_srgb, recolored * u_tint, u_tint_override.a);
    }
    if (u_use_vertex_color > 0.5) {
        base_srgb *= v_color_ao.rgb;
    }
    vec3 albedo = pow(max(base_srgb, vec3(0.0001)), vec3(2.2));
    float alpha = tex_a.a * u_alpha;

    // Distance-based exponential squared fog + subtle ground mist (softer vertically outdoors)
    float mist_falloff = mix(0.85, 0.24, u_is_outdoor);
    float height_mist = exp(-max(v_world_pos.y, 0.0) * mist_falloff) * mix(0.18, 0.28, u_is_outdoor);
    float fog_d = dist * u_fog_density * (1.0 + height_mist);
    float fog_factor = clamp(1.0 - exp(-(fog_d * fog_d)), 0.0, 1.0);
    // Keep very distant outdoor silhouettes slightly tinted by sky horizon mist
    vec3 fog_lin = pow(max(u_fog_color, vec3(0.0001)), vec3(2.2));

    if (u_unlit > 0.5) {
        vec3 col = albedo * max(u_emissive_strength, 1.0) + u_emissive_color * u_emissive_strength;
        vec3 out_col = mix(col, fog_lin, fog_factor * 0.65);
        if (u_apply_tonemap > 0.5) {
            out_col = pow(agx_tonemap(out_col * u_exposure), vec3(1.0 / 2.2));
        }
        frag_color = vec4(out_col, alpha);
        return;
    }

    vec4 orm = textureGrad(u_orm, uv, duv_dx, duv_dy);
    float rough = u_roughness_override >= 0.0 ? u_roughness_override : orm.r;
    float metal = u_metalness_override >= 0.0 ? u_metalness_override : orm.g;
    float cavity_ao = orm.b;
    float wetness = orm.a;

    // Glossy darkening & dual-layer wet puddle film boost on wet floors / outdoor rain surfaces
    float wet_coat = 0.0;
    if (u_is_wet_floor > 0.5 && wetness > 0.14) {
        wet_coat = smoothstep(0.14, 0.68, wetness);
        rough = mix(rough, 0.10, wet_coat * 0.68);
        albedo *= mix(1.0, 0.80, wet_coat * 0.55);
    } else if (u_is_outdoor > 0.5 && Ng.y > 0.55 && wetness > 0.25) {
        wet_coat = smoothstep(0.25, 0.78, wetness) * 0.65;
        rough = mix(rough, 0.14, wet_coat * 0.55);
    }

    // Normal mapping
    vec3 N = Ng;
    if (has_tbn && u_normal_strength > 0.001) {
        vec3 nm = textureGrad(u_normal, uv, duv_dx, duv_dy).xyz * 2.0 - 1.0;
        nm.xy *= u_normal_strength;
        N = normalize(T * nm.x + B * nm.y + Ng * nm.z);
    }

    // Subtle rain-ripple normal wobble on horizontal wet puddles
    vec3 N_coat = Ng;
    if (wet_coat > 0.2 && Ng.y > 0.75) {
        float rx = sin(v_world_pos.x * 11.0 + u_time * 3.2) * cos(v_world_pos.z * 9.5 - u_time * 2.7);
        float rz = cos(v_world_pos.x * 8.7 - u_time * 2.9) * sin(v_world_pos.z * 12.3 + u_time * 3.5);
        float rip_amp = mix(0.014, 0.048, u_is_outdoor) * wet_coat;
        N_coat = normalize(vec3(rx * rip_amp, 1.0, rz * rip_amp));
        N = normalize(mix(N, N_coat, wet_coat * 0.55));
    }

    float ao = clamp(v_color_ao.a * mix(0.64, 1.0, cavity_ao), 0.14, 1.0);

    // Hemisphere GI Sky / Ground bounce fill matching each biome's ceiling & floor tones
    vec3 amb_lin = pow(max(u_ambient_color, vec3(0.0001)), vec3(2.2));
    vec3 sky_lin = dot(u_sky_tint, vec3(1.0)) > 0.001
        ? pow(max(u_sky_tint, vec3(0.0001)), vec3(2.2))
        : amb_lin * 1.26;
    vec3 ground_lin = amb_lin * 0.58 + fog_lin * 0.14;
    float hemi = Ng.y * 0.5 + 0.5;
    float hemi_n = N.y * 0.5 + 0.5;
    vec3 hemi_col = mix(ground_lin, sky_lin, mix(hemi, hemi_n, 0.35));
    vec3 color = albedo * hemi_col * ao * (1.0 - metal * 0.55);

    // Ambient Fresnel environment sheen + dual-layer wet puddle sky reflection
    vec3 f0_amb = mix(vec3(0.04), albedo, metal);
    float ndv = max(dot(N, V), 0.001);
    vec3 F_amb = fresnel_schlick(ndv, f0_amb);
    float sheen_mask = max(wetness * 0.85, (1.0 - rough) * 0.55);
    color += F_amb * hemi_col * sheen_mask * (0.35 + 0.65 * hemi) * ao * 0.82;
    if (wet_coat > 0.05) {
        float ndv_c = max(dot(N_coat, V), 0.001);
        float F_coat = 0.04 + 0.96 * pow(clamp(1.0 - ndv_c, 0.0, 1.0), 4.8);
        vec3 refl_env = mix(fog_lin * 0.45, sky_lin * 0.72, clamp(reflect(-V, N_coat).y * 0.5 + 0.5, 0.0, 1.0));
        float coat_scale = u_is_outdoor > 0.5 ? 0.34 : (u_is_pool_tile > 0.5 ? 0.28 : 0.14);
        color += refl_env * F_coat * wet_coat * coat_scale * ao;
    }

    // Subtle directional sky key light for outdoor open-sky levels (moonlight / overcast sun)
    if (u_is_outdoor > 0.5) {
        vec3 sky_dir = normalize(vec3(0.32, 0.88, 0.28));
        color += ggx_brdf(N, V, sky_dir, albedo, rough, metal) * sky_lin * 0.92 * mix(0.55, 1.0, ao);
        if (wet_coat > 0.05) {
            color += sky_lin * clearcoat_spec(N_coat, V, sky_dir, 0.09) * wet_coat * 0.35;
        }
    }

    // Subtle overhead directional bounce & shimmering caustics for Poolrooms sunlit feeling
    if (u_is_pool_tile > 0.5) {
        vec3 sky_dir = normalize(vec3(0.28, 0.92, 0.22));
        color += ggx_brdf(N, V, sky_dir, albedo, rough, metal) * vec3(0.68, 0.92, 0.98) * 0.72 * ao;
        float water_mask = 1.0 - smoothstep(0.14, 1.65, v_world_pos.y);
        if (water_mask > 0.01) {
            float ca = caustic_pattern(v_world_pos.xz + N.xz * 0.25, u_time);
            float sub_tint = 1.0 - smoothstep(-0.08, 0.20, v_world_pos.y);
            color += vec3(0.24, 0.76, 0.82) * ca * water_mask * (0.28 + sub_tint * 0.48) * ao;
            albedo = mix(albedo, albedo * vec3(0.76, 0.98, 1.02), sub_tint * 0.52);
        }
    }

    // Smooth radial dust/mineral glint (eliminates harsh blocky square grid artifacts)
    float glint_energy = 0.0;
    if (dist < 10.0 && (wetness > 0.42 || rough < 0.28)) {
        vec2 gp = v_world_pos.xz * 14.0;
        vec2 gc = floor(gp);
        vec2 gf = fract(gp) - 0.5;
        float rnd = hash31(vec3(gc, 0.0));
        if (rnd > 0.93) {
            float rdot = smoothstep(0.22, 0.02, length(gf));
            float phase = sin(u_time * 1.4 + rnd * 91.0) * 0.5 + 0.5;
            glint_energy = (1.0 - smoothstep(4.0, 10.0, dist)) * phase * rdot * 0.22;
        }
    }

    // Dynamic point lights (nearest 8 ceiling lamps / streetlamps / strobes)
    for (int i = 0; i < 8; i++) {
        if (i >= u_num_lights) break;
        vec3 lp = u_light_pos[i].xyz;
        float radius = max(u_light_pos[i].w, 1.0);
        vec3 lc = u_light_color[i].rgb;
        float down_bias = u_light_color[i].w;
        vec3 to_l = lp - v_world_pos;
        float d2 = dot(to_l, to_l);
        if (d2 > radius * radius) continue;
        float d = sqrt(max(d2, 0.0001));
        vec3 L = to_l / d;
        float atten = clamp(1.0 - d / radius, 0.0, 1.0);
        atten = (atten * atten) / (1.0 + 0.16 * d2);
        float dir_factor = mix(1.0, smoothstep(-0.35, 0.55, -L.y), down_bias);
        vec3 rad = lc * atten * dir_factor;
        color += ggx_brdf(N, V, L, albedo, rough, metal) * rad * mix(0.62, 1.0, ao);
        if (wet_coat > 0.05) {
            color += rad * clearcoat_spec(N_coat, V, L, mix(0.14, 0.06, wet_coat)) * wet_coat * 0.85;
        }
        if (glint_energy > 0.01) {
            color += rad * glint_energy * max(dot(N, L), 0.0) * 0.16;
        }
    }

    // Dynamic neon glowstick flares & sector objective beacons (nearest 4)
    for (int i = 0; i < 4; i++) {
        if (i >= u_num_flares) break;
        vec3 fp = u_flare_pos[i].xyz;
        float frad = max(u_flare_pos[i].w, 1.0);
        vec3 fc = u_flare_color[i].rgb;
        vec3 to_f = fp - v_world_pos;
        float d2 = dot(to_f, to_f);
        if (d2 > frad * frad) continue;
        float d = sqrt(max(d2, 0.0001));
        vec3 L = to_f / d;
        float atten = clamp(1.0 - d / frad, 0.0, 1.0);
        atten = (atten * atten) / (1.0 + 0.32 * d2);
        vec3 rad = fc * atten * 2.25;
        color += ggx_brdf(N, V, L, albedo, rough, metal) * rad;
        if (wet_coat > 0.05) {
            color += rad * clearcoat_spec(N_coat, V, L, 0.08) * wet_coat * 0.72;
        }
    }

    // Enhanced Handheld Flashlight Optical Spotlight
    if (u_flash_intensity > 0.005) {
        vec3 to_fl = u_flash_pos - v_world_pos;
        float fd = length(to_fl);
        if (fd < 38.0) {
            vec3 L = to_fl / max(fd, 0.0001);
            // Tiny handheld micro-jitter keeps beam feeling alive
            vec3 fdir = normalize(u_flash_dir + vec3(
                sin(u_time * 13.7) * 0.0014,
                cos(u_time * 17.3) * 0.0011,
                0.0
            ));
            float theta = dot(-L, fdir);
            float outer = 0.76;  // wide peripheral glass lens spill
            float inner = 0.942; // crisp center hotspot
            float spot = smoothstep(outer, inner, theta);
            float hotspot = smoothstep(0.935, 0.985, theta);

            // Optical collimator lens color: warm halogen center -> cooler outer spill + chromatic edge ring!
            vec3 beam_tint = mix(vec3(0.90, 0.95, 1.05), vec3(1.06, 0.99, 0.88), smoothstep(0.80, 0.96, theta));
            float inner_amber = smoothstep(0.81, 0.85, theta) * (1.0 - smoothstep(0.85, 0.89, theta));
            float outer_cyan = smoothstep(0.77, 0.80, theta) * (1.0 - smoothstep(0.80, 0.835, theta));
            vec3 lens_col = u_flash_color * beam_tint
                + vec3(0.28, 0.16, 0.03) * inner_amber
                + vec3(0.04, 0.19, 0.28) * outer_cyan;

            float ring = (inner_amber * 0.16) + (outer_cyan * 0.12);
            float cone = clamp(spot + ring + hotspot * 0.28, 0.0, 1.45);
            float range_fade = clamp(1.0 - fd / 38.0, 0.0, 1.0);
            float atten = (range_fade * range_fade) / (1.0 + 0.058 * fd * fd);
            vec3 fl_rad = lens_col * (u_flash_intensity * 4.35 * cone * atten);

            color += ggx_brdf(N, V, L, albedo, rough, metal) * fl_rad;
            // Subtle close-range wall bounce spill
            if (fd < 6.5) {
                float bounce = (1.0 - fd / 6.5) * spot * 0.18 * u_flash_intensity;
                color += albedo * u_flash_color * bounce * ao;
            }
            // Dramatic wet puddle gleaming reflection boost when flashlight sweeps across water/wax!
            if (wet_coat > 0.05) {
                color += fl_rad * clearcoat_spec(N_coat, V, L, mix(0.11, 0.045, wet_coat)) * (0.65 + wet_coat * 1.15);
            }
            if (glint_energy > 0.01) {
                color += fl_rad * glint_energy * max(dot(N, L), 0.0) * 0.22;
            }
        }
    }

    // Emissive contribution (fluorescent tubes, exit signs, neon arcade LEDs, CRT glow)
    color += u_emissive_color * u_emissive_strength;

    // Blend atmospheric exponential squared fog
    vec3 final_col = mix(color, fog_lin, fog_factor);

    if (u_apply_tonemap > 0.5) {
        final_col = pow(agx_tonemap(final_col * u_exposure), vec3(1.0 / 2.2));
    }
    frag_color = vec4(final_col, alpha);
}
"#;

pub const WATER_VS: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;
layout(location = 3) in vec3 a_tangent;
layout(location = 4) in vec4 a_color_ao;

uniform mat4 u_view_proj;
uniform float u_time;

out vec3 v_world_pos;
out vec2 v_uv;
out float v_edge_ao;

void main() {
    vec3 p = a_pos;
    p.y += sin(p.x * 1.45 + u_time * 1.8) * 0.009 + cos(p.z * 1.75 - u_time * 1.4) * 0.009;
    v_world_pos = p;
    v_uv = a_uv;
    v_edge_ao = a_color_ao.a;
    gl_Position = u_view_proj * vec4(p, 1.0);
}
"#;

pub const WATER_FS: &str = r#"#version 300 es
precision highp float;

in vec3 v_world_pos;
in vec2 v_uv;
in float v_edge_ao;

out vec4 frag_color;

uniform vec3 u_cam_pos;
uniform float u_time;
uniform vec3 u_fog_color;
uniform float u_fog_density;
uniform vec3 u_flash_pos;
uniform vec3 u_flash_dir;
uniform float u_flash_intensity;
uniform int u_num_lights;
uniform vec4 u_light_pos[8];
uniform vec4 u_light_color[8];
uniform float u_apply_tonemap;
uniform float u_exposure;

// Optional v2.0 water biome palette overrides
uniform vec3 u_water_tint;
uniform vec3 u_sky_tint;

vec3 water_normal(vec2 p, float t) {
    float wx1 = cos(p.x * 2.1 + t * 1.6 + sin(p.y * 1.3 - t * 1.1)) * 0.075;
    float wz1 = sin(p.y * 2.3 - t * 1.4 + cos(p.x * 1.6 + t * 0.9)) * 0.075;
    float wx2 = cos((p.x + p.y) * 4.4 - t * 2.4) * 0.032;
    float wz2 = sin((p.x - p.y) * 4.1 + t * 2.1) * 0.032;
    float wx3 = cos(p.x * 8.2 + p.y * 3.1 + t * 3.0) * 0.016;
    float wz3 = sin(p.y * 7.8 - p.x * 2.7 - t * 2.8) * 0.016;
    return normalize(vec3(-(wx1 + wx2 + wx3), 1.0, -(wz1 + wz2 + wz3)));
}

vec3 agx_default_contrast_approx(vec3 x) {
    vec3 x2 = x * x;
    vec3 x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4
         - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

vec3 agx_tonemap(vec3 val) {
    val = max(val, vec3(0.0));
    const mat3 agx_mat = mat3(
        0.842479062253094, 0.0423282422610123, 0.0423756549057051,
        0.0784335999999992, 0.878468636469772, 0.0784336,
        0.0792237451477643, 0.0791661274605434, 0.879142973793104
    );
    const mat3 agx_mat_inv = mat3(
        1.19687900512017, -0.0528968517574562, -0.0529716355144438,
        -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
        -0.0990297440797205, -0.0989611768448433, 1.15107367264116
    );
    val = agx_mat * val;
    val = clamp(log2(max(val, vec3(1e-6))), -12.47393, 4.026069);
    val = (val + 12.47393) / 16.5;
    val = clamp(agx_default_contrast_approx(val), 0.0, 1.0);
    val = max(agx_mat_inv * val, vec3(0.0));
    return clamp(pow(val, vec3(2.2)), 0.0, 1.0);
}

void main() {
    vec3 to_cam = u_cam_pos - v_world_pos;
    float dist = length(to_cam);
    vec3 V = to_cam / max(dist, 0.0001);
    vec3 N = water_normal(v_world_pos.xz, u_time);

    float ndv = max(dot(N, V), 0.001);
    float fresnel = 0.04 + 0.96 * pow(clamp(1.0 - ndv, 0.0, 1.0), 4.2);

    vec3 deep_col = dot(u_water_tint, vec3(1.0)) > 0.001
        ? u_water_tint
        : vec3(0.06, 0.34, 0.38);
    vec3 refl_col = dot(u_sky_tint, vec3(1.0)) > 0.001
        ? pow(max(u_sky_tint, vec3(0.0001)), vec3(2.2)) * 0.42 + deep_col * 0.62
        : vec3(0.08, 0.16, 0.22) + deep_col * 0.55;
    vec3 col = mix(deep_col, refl_col, clamp(fresnel * 0.85, 0.10, 0.72));

    // Specular glints from overhead skylight / moon
    vec3 sky_l = normalize(vec3(0.24, 0.95, 0.18));
    vec3 h_sky = normalize(V + sky_l);
    col += mix(vec3(0.75, 0.98, 1.0), refl_col * 1.4, 0.45) * pow(max(dot(N, h_sky), 0.0), 110.0) * 1.25;

    for (int i = 0; i < 8; i++) {
        if (i >= u_num_lights) break;
        vec3 to_l = u_light_pos[i].xyz - v_world_pos;
        float r = max(u_light_pos[i].w, 1.0);
        float d2 = dot(to_l, to_l);
        if (d2 > r * r) continue;
        float d = sqrt(max(d2, 0.0001));
        vec3 L = to_l / d;
        vec3 H = normalize(V + L);
        float spec = pow(max(dot(N, H), 0.0), 96.0);
        float atten = clamp(1.0 - d / r, 0.0, 1.0);
        col += u_light_color[i].rgb * spec * atten * 1.05;
    }

    if (u_flash_intensity > 0.005) {
        vec3 to_fl = u_flash_pos - v_world_pos;
        float fd = length(to_fl);
        if (fd < 34.0) {
            vec3 L = to_fl / max(fd, 0.0001);
            float theta = dot(-L, normalize(u_flash_dir));
            float cone = smoothstep(0.76, 0.95, theta);
            vec3 H = normalize(V + L);
            float spec = pow(max(dot(N, H), 0.0), 150.0);
            col += vec3(1.0, 0.97, 0.88) * spec * cone * u_flash_intensity * 2.8 / (1.0 + 0.05 * fd * fd);
        }
    }

    // Subtle shimmering edge foam / meniscus against tiled walls, pillars, or wooden piers
    float foam = smoothstep(0.78, 0.42, v_edge_ao) * 0.14;
    vec3 foam_col = mix(vec3(0.58, 0.78, 0.84), refl_col * 1.25, 0.35);
    col = mix(col, foam_col, foam);

    float fog_d = dist * u_fog_density;
    float fog_factor = clamp(1.0 - exp(-(fog_d * fog_d)), 0.0, 1.0);
    vec3 fog_lin = pow(max(u_fog_color, vec3(0.0001)), vec3(2.2));
    vec3 out_col = mix(col, fog_lin, fog_factor);
    if (u_apply_tonemap > 0.5) {
        out_col = pow(agx_tonemap(out_col * u_exposure), vec3(1.0 / 2.2));
    }
    float alpha = clamp(mix(0.62, 0.90, fresnel) + foam * 0.25, 0.58, 0.94);
    frag_color = vec4(out_col, alpha);
}
"#;

pub const VOL_VS: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_normal;
layout(location = 2) in vec2 a_uv;

uniform mat4 u_view_proj;
uniform mat4 u_model;
uniform mat3 u_normal_mat;

out vec3 v_world_pos;
out vec3 v_normal;
out vec2 v_uv;

void main() {
    vec4 wp = u_model * vec4(a_pos, 1.0);
    v_world_pos = wp.xyz;
    v_normal = normalize(u_normal_mat * a_normal);
    v_uv = a_uv;
    gl_Position = u_view_proj * wp;
}
"#;

pub const VOL_FS: &str = r#"#version 300 es
precision highp float;

in vec3 v_world_pos;
in vec3 v_normal;
in vec2 v_uv;

out vec4 frag_color;

uniform vec3 u_cam_pos;
uniform vec3 u_color;
uniform float u_opacity;
uniform float u_time;
uniform float u_edge_power;
uniform float u_fog_density;

void main() {
    vec3 to_cam = u_cam_pos - v_world_pos;
    float dist = length(to_cam);
    vec3 V = to_cam / max(dist, 0.0001);
    float fres = pow(clamp(abs(dot(normalize(v_normal), V)), 0.0, 1.0), u_edge_power);
    float vfade = smoothstep(0.0, 0.38, v_uv.y) * smoothstep(1.0, 0.72, v_uv.y);
    float dust = 0.85 + 0.15 * sin(v_world_pos.y * 5.2 - u_time * 1.1 + v_world_pos.x * 3.1)
               * cos(v_world_pos.z * 4.7 + u_time * 0.7);
    float fog_atten = exp(-(dist * u_fog_density * 0.85) * (dist * u_fog_density * 0.85));
    float a = fres * vfade * u_opacity * dust * fog_atten;
    frag_color = vec4(u_color * a, a);
}
"#;

/// Animated open-sky dome shader for outdoor levels (L9, L10, L11, L14, L69, L94, L97).
/// Drawn as a fullscreen triangle with depth testing disabled before opaque world geometry.
pub const SKY_VS: &str = r#"#version 300 es
precision highp float;

out vec2 v_ndc;

void main() {
    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
    v_ndc = pos;
    gl_Position = vec4(pos, 0.9999, 1.0);
}
"#;

pub const SKY_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_ndc;
out vec4 frag_color;

uniform vec3 u_cam_fwd;
uniform vec3 u_cam_right;
uniform vec3 u_cam_up;
uniform float u_tan_half_fov;
uniform float u_aspect;
uniform float u_time;
uniform int u_sky_style;
// 0 = L9 Starless Night + faint veiled moon
// 1 = L10 Overcast Wheatfield stratus clouds
// 2 = L11 Metropolis twilight/daylight haze
// 3 = L14 Starlit Indigo + glowing crimson moon
// 4 = L69 Impenetrable storm fog void + subtle lightning flash
// 5 = L94 Pastel blue stop-motion sky <-> eerie night transition
// 6 = L97 Stormy crescent moon sea sky + sweeping lighthouse glow
uniform vec3 u_fog_color;
uniform vec3 u_sky_zenith;
uniform vec3 u_sky_horizon;
uniform float u_exposure;
uniform float u_apply_tonemap;

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + vec2(1.0, 0.0));
    float c = hash21(i + vec2(0.0, 1.0));
    float d = hash21(i + vec2(1.0, 1.0));
    return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

float fbm(vec2 p) {
    float v = 0.0;
    float a = 0.5;
    for (int i = 0; i < 4; i++) {
        v += a * vnoise(p);
        p = p * 2.04 + vec2(13.7, 7.3);
        a *= 0.5;
    }
    return v;
}

vec3 agx_default_contrast_approx(vec3 x) {
    vec3 x2 = x * x;
    vec3 x4 = x2 * x2;
    return 15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4
         - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x - 0.00232;
}

vec3 agx_tonemap(vec3 val) {
    val = max(val, vec3(0.0));
    const mat3 agx_mat = mat3(
        0.842479062253094, 0.0423282422610123, 0.0423756549057051,
        0.0784335999999992, 0.878468636469772, 0.0784336,
        0.0792237451477643, 0.0791661274605434, 0.879142973793104
    );
    const mat3 agx_mat_inv = mat3(
        1.19687900512017, -0.0528968517574562, -0.0529716355144438,
        -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
        -0.0990297440797205, -0.0989611768448433, 1.15107367264116
    );
    val = agx_mat * val;
    val = clamp(log2(max(val, vec3(1e-6))), -12.47393, 4.026069);
    val = (val + 12.47393) / 16.5;
    val = clamp(agx_default_contrast_approx(val), 0.0, 1.0);
    val = max(agx_mat_inv * val, vec3(0.0));
    return clamp(pow(val, vec3(2.2)), 0.0, 1.0);
}

void main() {
    vec3 dir = normalize(
        u_cam_fwd
        + u_cam_right * (v_ndc.x * u_tan_half_fov * u_aspect)
        + u_cam_up * (v_ndc.y * u_tan_half_fov)
    );
    float up = clamp(dir.y, -0.2, 1.0);
    float h_grad = pow(clamp(up, 0.0, 1.0), 0.62);

    vec3 fog_lin = pow(max(u_fog_color, vec3(0.0001)), vec3(2.2));
    vec3 zen_lin = dot(u_sky_zenith, vec3(1.0)) > 0.001
        ? pow(max(u_sky_zenith, vec3(0.0001)), vec3(2.2))
        : fog_lin * 0.45;
    vec3 hor_lin = dot(u_sky_horizon, vec3(1.0)) > 0.001
        ? pow(max(u_sky_horizon, vec3(0.0001)), vec3(2.2))
        : fog_lin;

    vec3 col = mix(hor_lin, zen_lin, h_grad);
    vec2 sky_uv = dir.xz / max(abs(dir.y) + 0.16, 0.16);

    if (u_sky_style == 0) {
        // Level 9 — Starless overcast night + eerie veiled crescent moon mist
        float cloud = fbm(sky_uv * 1.4 + vec2(u_time * 0.015, -u_time * 0.010));
        col += vec3(0.018, 0.024, 0.040) * cloud * smoothstep(0.0, 0.35, up);
        vec3 moon_d = normalize(vec3(-0.35, 0.48, -0.78));
        float md = dot(dir, moon_d);
        float halo = pow(max(md, 0.0), 22.0) * 0.14;
        float disc = smoothstep(0.9965, 0.9980, md);
        float cut = smoothstep(0.9962, 0.9978, dot(dir, normalize(moon_d + vec3(0.026, 0.012, 0.0))));
        float crescent = clamp(disc - cut, 0.0, 1.0);
        col += vec3(0.72, 0.80, 0.96) * (crescent * (1.0 - cloud * 0.55) * 1.15 + halo);
    } else if (u_sky_style == 1) {
        // Level 10 — Calm overcast wheatfield stratus clouds
        float c1 = fbm(sky_uv * 1.3 + vec2(u_time * 0.018, u_time * 0.006));
        float c2 = fbm(sky_uv * 2.8 - vec2(u_time * 0.010, -u_time * 0.014));
        float clouds = smoothstep(0.32, 0.78, c1 * 0.7 + c2 * 0.35);
        col = mix(col, vec3(0.58, 0.62, 0.66), clouds * 0.52 * smoothstep(-0.02, 0.25, up));
        vec3 sun_d = normalize(vec3(0.42, 0.52, -0.72));
        col += vec3(0.95, 0.90, 0.78) * pow(max(dot(dir, sun_d), 0.0), 16.0) * 0.25;
    } else if (u_sky_style == 2) {
        // Level 11 — Quiet metropolis daylight/twilight haze
        float c = fbm(sky_uv * 1.5 + vec2(u_time * 0.012, 0.0));
        col = mix(col, vec3(0.72, 0.80, 0.88), smoothstep(0.42, 0.82, c) * 0.36 * smoothstep(0.0, 0.28, up));
        vec3 sun_d = normalize(vec3(-0.28, 0.42, -0.84));
        col += vec3(1.0, 0.86, 0.68) * pow(max(dot(dir, sun_d), 0.0), 32.0) * 0.55;
        // Soft horizon city smog warmth
        col += vec3(0.16, 0.12, 0.08) * exp(-abs(up) * 8.0);
    } else if (u_sky_style == 3) {
        // Level 14 — Starlit indigo sky & iconic glowing crimson moon!
        vec2 sp = sky_uv * 92.0;
        vec2 sc = floor(sp);
        vec2 sf = fract(sp) - 0.5;
        float sr = hash21(sc);
        vec2 jitter = (vec2(hash21(sc + 3.1), hash21(sc + 7.7)) - 0.5) * 0.45;
        float sdot = smoothstep(0.24, 0.03, length(sf - jitter));
        float star = step(0.985, sr) * sdot * (0.55 + 0.45 * sin(u_time * 2.4 + sr * 40.0));
        col += vec3(0.90, 0.86, 1.0) * star * smoothstep(0.04, 0.28, up) * 0.95;
        float veil = fbm(sky_uv * 1.6 + vec2(u_time * 0.012, -u_time * 0.008));
        col += vec3(0.10, 0.02, 0.06) * veil * smoothstep(0.0, 0.35, up);
        vec3 moon_d = normalize(vec3(0.18, 0.44, -0.88));
        float md = dot(dir, moon_d);
        float corona = pow(max(md, 0.0), 18.0) * 0.45 + pow(max(md, 0.0), 140.0) * 1.1;
        float disc = smoothstep(0.9950, 0.9964, md);
        float crater = fbm(dir.xy * 26.0);
        col += vec3(1.15, 0.16, 0.26) * corona;
        col = mix(col, vec3(1.65, 0.32, 0.40) * (0.82 + crater * 0.28), disc);
    } else if (u_sky_style == 4) {
        // Level 69 — Impenetrable stormy fog void + occasional distant sheet lightning
        float cloud = fbm(sky_uv * 2.2 + vec2(u_time * 0.045, u_time * 0.022));
        float pulse = pow(max(sin(u_time * 0.73) * sin(u_time * 3.1 + 1.2), 0.0), 14.0);
        col += vec3(0.04, 0.05, 0.07) * cloud * smoothstep(0.0, 0.30, up);
        col += vec3(0.32, 0.38, 0.48) * pulse * smoothstep(0.05, 0.60, up) * cloud;
    } else if (u_sky_style == 5) {
        // Level 94 — Dreamy pastel blue stop-motion sky transitioning into eerie starlit night!
        float cycle = sin(u_time * 0.09) * 0.5 + 0.5;
        vec3 day_z = vec3(0.12, 0.44, 0.88);
        vec3 day_h = vec3(0.55, 0.76, 0.92);
        vec3 night_z = vec3(0.015, 0.012, 0.045);
        vec3 night_h = vec3(0.055, 0.032, 0.095);
        col = mix(mix(day_h, day_z, h_grad), mix(night_h, night_z, h_grad), cycle);
        // Painted puffy clouds
        float c = fbm(sky_uv * 1.15 + vec2(u_time * 0.020, 0.0));
        float puff = smoothstep(0.46, 0.72, c) * smoothstep(0.02, 0.24, up);
        vec3 cloud_col = mix(vec3(0.96, 0.97, 0.99), vec3(0.14, 0.10, 0.22), cycle);
        col = mix(col, cloud_col, puff * 0.82);
        // Smooth pinpoint circular stars fade in during night phase
        vec2 sp = sky_uv * 85.0;
        vec2 sf = fract(sp) - 0.5;
        float sr = hash21(floor(sp));
        float sdot = smoothstep(0.22, 0.03, length(sf));
        float star = step(0.986, sr) * sdot * cycle * smoothstep(0.06, 0.30, up);
        col += vec3(0.95, 0.92, 1.0) * star * 1.0;
    } else {
        // Level 97 — Crescent moon stormy sea sky + rotating lighthouse beam sweep haze
        vec2 sp = sky_uv * 96.0;
        vec2 sf = fract(sp) - 0.5;
        float sr = hash21(floor(sp));
        float sdot = smoothstep(0.22, 0.03, length(sf));
        float star = step(0.988, sr) * sdot * smoothstep(0.08, 0.35, up) * 0.75;
        col += vec3(0.75, 0.88, 1.0) * star;
        float cloud = fbm(sky_uv * 1.8 + vec2(u_time * 0.032, -u_time * 0.012));
        col += vec3(0.025, 0.045, 0.075) * cloud;
        vec3 moon_d = normalize(vec3(-0.42, 0.38, -0.82));
        float md = dot(dir, moon_d);
        float disc = smoothstep(0.9958, 0.9974, md);
        float cut = smoothstep(0.9954, 0.9970, dot(dir, normalize(moon_d + vec3(0.030, 0.010, 0.0))));
        float crescent = clamp(disc - cut, 0.0, 1.0);
        col += vec3(0.86, 0.93, 1.05) * (crescent * 1.4 + pow(max(md, 0.0), 26.0) * 0.22);
        // Sweeping volumetric lighthouse shaft glow in the sky mist
        float sweep_a = u_time * 0.55;
        vec2 beam_xz = vec2(cos(sweep_a), sin(sweep_a));
        float align = max(dot(normalize(dir.xz + vec2(1e-4)), beam_xz), 0.0);
        float beam = pow(align, 28.0) * exp(-abs(dir.y - 0.14) * 14.0) * 0.45;
        col += vec3(1.0, 0.96, 0.78) * beam;
    }

    // Seamless blend right into horizon fog color so walls & sky merge effortlessly
    float hor_blend = exp(-max(dir.y, 0.0) * 14.0);
    col = mix(col, fog_lin, clamp(hor_blend, 0.0, 1.0));

    if (u_apply_tonemap > 0.5) {
        col = pow(agx_tonemap(col * u_exposure), vec3(1.0 / 2.2));
    }
    frag_color = vec4(col, 1.0);
}
"#;

/// Soft GPU billboarded atmospheric particle shader wrapping infinitely around camera.
pub const PARTICLE_VS: &str = r#"#version 300 es
precision highp float;

layout(location = 0) in vec3 a_seed;   // [0..1]^3 random seed per particle
layout(location = 1) in vec2 a_corner; // (-1..1, -1..1) quad corner

uniform mat4 u_view_proj;
uniform vec3 u_cam_pos;
uniform vec3 u_cam_right;
uniform vec3 u_cam_up;
uniform float u_time;
uniform int u_kind;
uniform float u_ceiling_h;

out vec2 v_corner;
out vec3 v_color;
out float v_alpha;
out float v_dist;
flat out int v_kind;

vec3 hash33(vec3 p) {
    p = fract(p * vec3(0.1031, 0.1030, 0.0973));
    p += dot(p, p.yxz + 33.33);
    return fract((p.xxy + p.yxx) * p.zyx);
}

void main() {
    v_kind = u_kind;
    v_corner = a_corner;
    if (u_kind == 0) {
        gl_Position = vec4(2.0, 2.0, 2.0, 1.0);
        v_alpha = 0.0;
        v_color = vec3(0.0);
        v_dist = 999.0;
        return;
    }

    vec3 rnd = hash33(a_seed * 17.31);
    float box_xz = 22.0;
    float box_y = 6.0;

    // Velocity & drift per ParticleKind (matches backrooms-core::levels::ParticleKind)
    vec3 vel = vec3(0.12, 0.04, 0.08);
    float sway_amp = 0.25;
    float size = 0.045;
    vec2 stretch = vec2(1.0, 1.0);
    vec3 col = vec3(1.0, 0.94, 0.72);
    float alpha = 0.48;
    float spin_rate = 0.0;
    bool world_up_streak = false;

    if (u_kind == 1) {
        // DustMotes: warm golden drifting specks
        vel = vec3(0.08, 0.03 + rnd.y * 0.04, -0.06);
        sway_amp = 0.35;
        size = mix(0.011, 0.024, rnd.x);
        col = vec3(1.0, 0.91, 0.66);
        alpha = mix(0.14, 0.34, rnd.z);
    } else if (u_kind == 2) {
        // Steam: rising soft warm mist wisps
        vel = vec3(0.10, 0.72 + rnd.y * 0.45, 0.06);
        sway_amp = 0.45;
        size = mix(0.14, 0.28, rnd.x);
        col = vec3(0.92, 0.85, 0.78);
        alpha = mix(0.035, 0.085, rnd.z);
    } else if (u_kind == 3) {
        // Sparks: snapping cyan/amber electrical flecks
        vel = vec3(0.25 * (rnd.x - 0.5) * 3.0, -2.4 - rnd.y * 2.0, 0.25 * (rnd.z - 0.5) * 3.0);
        sway_amp = 0.08;
        size = mix(0.022, 0.042, rnd.x);
        stretch = vec2(0.45, 3.2);
        col = rnd.y > 0.45 ? vec3(0.45, 0.92, 1.0) : vec3(1.0, 0.72, 0.28);
        float flash = step(0.68, sin(u_time * 9.0 + rnd.x * 50.0) * 0.5 + 0.5);
        alpha = mix(0.25, 0.95, flash);
        world_up_streak = true;
    } else if (u_kind == 4) {
        // WaterMist: cool floating Poolrooms/ocean droplets
        vel = vec3(0.16, 0.10 + rnd.y * 0.12, -0.10);
        sway_amp = 0.30;
        size = mix(0.018, 0.046, rnd.x);
        col = vec3(0.76, 0.97, 1.0);
        alpha = mix(0.09, 0.20, rnd.z);
    } else if (u_kind == 5) {
        // Spores: bioluminescent cavern teal/emerald motes
        vel = vec3(0.06, 0.14 + rnd.y * 0.16, 0.05);
        sway_amp = 0.55;
        size = mix(0.032, 0.068, rnd.x);
        col = mix(vec3(0.16, 0.98, 0.78), vec3(0.42, 0.85, 1.0), rnd.y);
        alpha = mix(0.35, 0.78, sin(u_time * 2.1 + rnd.z * 20.0) * 0.5 + 0.5);
    } else if (u_kind == 6) {
        // Rain: fast diagonal streaked droplets
        vel = vec3(-1.4, -12.5 - rnd.y * 3.0, -0.8);
        sway_amp = 0.0;
        size = mix(0.042, 0.065, rnd.x);
        stretch = vec2(0.18, 6.2);
        col = vec3(0.72, 0.82, 0.96);
        alpha = mix(0.26, 0.52, rnd.z);
        world_up_streak = true;
    } else if (u_kind == 7) {
        // CrimsonPetals: fluttering tumbling eerie red petals in L14
        vel = vec3(0.55, -0.58 - rnd.y * 0.35, 0.32);
        sway_amp = 0.75;
        size = mix(0.055, 0.095, rnd.x);
        stretch = vec2(1.15, 0.68);
        col = mix(vec3(0.95, 0.14, 0.28), vec3(0.68, 0.06, 0.18), rnd.y);
        alpha = 0.82;
        spin_rate = 2.6;
    } else if (u_kind == 8) {
        // Confetti: colorful spinning party rectangles in Level Fun =)
        vel = vec3(0.18, -1.05 - rnd.y * 0.45, -0.14);
        sway_amp = 0.65;
        size = mix(0.048, 0.075, rnd.x);
        stretch = vec2(1.25, 0.65);
        int c_id = int(rnd.z * 5.0);
        if (c_id == 0) col = vec3(1.0, 0.32, 0.46);
        else if (c_id == 1) col = vec3(1.0, 0.88, 0.22);
        else if (c_id == 2) col = vec3(0.22, 0.88, 1.0);
        else if (c_id == 3) col = vec3(0.96, 0.36, 0.98);
        else col = vec3(0.32, 0.98, 0.58);
        alpha = 0.90;
        spin_rate = 4.8;
    } else if (u_kind == 9) {
        // Embers: fierce rising orange/crimson sparks in Level !
        vel = vec3(0.35, 1.85 + rnd.y * 1.4, -0.25);
        sway_amp = 0.55;
        size = mix(0.030, 0.065, rnd.x);
        stretch = vec2(0.75, 1.75);
        col = mix(vec3(1.25, 0.22, 0.08), vec3(1.45, 0.72, 0.16), rnd.z);
        alpha = mix(0.55, 0.98, sin(u_time * 7.5 + rnd.x * 30.0) * 0.5 + 0.5);
    } else {
        // NeonMotes (10): drifting cyan/magenta/violet dream dust for L3999 & L906
        vel = vec3(0.10, 0.18 + rnd.y * 0.20, -0.08);
        sway_amp = 0.45;
        size = mix(0.032, 0.066, rnd.x);
        col = rnd.z > 0.66 ? vec3(1.15, 0.26, 0.86)
            : (rnd.z > 0.33 ? vec3(0.20, 1.15, 1.18) : vec3(0.78, 0.48, 1.25));
        alpha = mix(0.38, 0.82, sin(u_time * 2.5 + rnd.y * 19.0) * 0.5 + 0.5);
    }

    vec3 box = vec3(box_xz, box_y, box_xz);
    vec3 half_box = box * 0.5;
    vec3 base_pos = a_seed * box + vel * u_time;
    vec3 sway = vec3(
        sin(u_time * (0.9 + rnd.x * 1.1) + rnd.z * 25.0),
        sin(u_time * (0.7 + rnd.y * 0.9) + rnd.x * 19.0) * 0.35,
        cos(u_time * (0.8 + rnd.z * 1.0) + rnd.y * 23.0)
    ) * sway_amp;

    // Wrap infinitely inside scrolling box around camera
    vec3 rel = mod(base_pos + sway - u_cam_pos + half_box, box) - half_box;
    vec3 center = u_cam_pos + rel;

    // Keep particles gracefully bounded between floor (0.05) and ceiling
    float ceil_lim = max(u_ceiling_h - 0.12, 1.2);
    float y_fade = smoothstep(0.02, 0.32, center.y) * (1.0 - smoothstep(ceil_lim - 0.55, ceil_lim + 0.10, center.y));
    float d = length(rel);
    float dist_fade = smoothstep(0.95, 2.25, d) * (1.0 - smoothstep(7.5, 11.2, d));

    vec2 c = a_corner * stretch * size;
    if (spin_rate > 0.01) {
        float ang = u_time * spin_rate + rnd.x * 18.0;
        float ca = cos(ang);
        float sa = sin(ang);
        c = vec2(c.x * ca - c.y * sa, c.x * sa + c.y * ca);
    }

    vec3 right_axis = u_cam_right;
    vec3 up_axis = world_up_streak ? normalize(vec3(vel.x * 0.12, 1.0, vel.z * 0.12)) : u_cam_up;
    vec3 world_pos = center + right_axis * c.x + up_axis * c.y;

    v_color = col;
    v_alpha = alpha * y_fade * dist_fade;
    v_dist = d;
    gl_Position = u_view_proj * vec4(world_pos, 1.0);
}
"#;

pub const PARTICLE_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_corner;
in vec3 v_color;
in float v_alpha;
in float v_dist;
flat in int v_kind;

out vec4 frag_color;

uniform float u_fog_density;

void main() {
    if (v_alpha < 0.005) discard;
    float r = length(v_corner);
    float shape = 0.0;

    if (v_kind == 6) {
        // Sharp elongated raindrop streak
        float core_x = 1.0 - smoothstep(0.0, 0.85, abs(v_corner.x));
        float tip_y = 1.0 - smoothstep(0.2, 1.0, abs(v_corner.y));
        shape = core_x * tip_y;
    } else if (v_kind == 8) {
        // Crisp spinning confetti rectangle
        float mx = 1.0 - smoothstep(0.75, 1.0, abs(v_corner.x));
        float my = 1.0 - smoothstep(0.72, 1.0, abs(v_corner.y));
        shape = mx * my;
    } else if (v_kind == 7) {
        // Soft curved crimson petal oval
        float p = length(vec2(v_corner.x * 0.92, v_corner.y * 1.18 - v_corner.x * v_corner.x * 0.25));
        shape = 1.0 - smoothstep(0.45, 0.95, p);
    } else if (v_kind == 2) {
        // Extra soft billowing steam puff
        shape = pow(max(1.0 - smoothstep(0.0, 1.0, r), 0.0), 1.8);
    } else {
        // Luminous soft radial mote / spore / ember / spark
        shape = exp(-r * r * 3.8) * (1.0 - smoothstep(0.78, 1.0, r));
    }

    float fog_a = exp(-(v_dist * u_fog_density * 0.72) * (v_dist * u_fog_density * 0.72));
    float a = shape * v_alpha * fog_a;
    if (a < 0.004) discard;
    frag_color = vec4(v_color * a, a);
}
"#;

pub const POST_VS: &str = r#"#version 300 es
precision highp float;

out vec2 v_uv;

void main() {
    // Fullscreen triangle covering [-1, 1] using gl_VertexID (no vertex buffer required).
    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
    v_uv = pos * 0.5 + 0.5;
    gl_Position = vec4(pos, 0.0, 1.0);
}
"#;

pub const BLOOM_EXTRACT_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;
out vec4 frag_color;

uniform sampler2D u_scene;
uniform float u_threshold;

void main() {
    vec3 c = texture(u_scene, v_uv).rgb;
    float lum = dot(c, vec3(0.2126, 0.7152, 0.0722));
    float knee = 0.28;
    float soft = clamp(lum - u_threshold + knee, 0.0, 2.0 * knee);
    soft = (soft * soft) / (4.0 * knee + 1e-4);
    float contrib = max(soft, lum - u_threshold) / max(lum, 1e-4);
    frag_color = vec4(c * clamp(contrib, 0.0, 2.8), 1.0);
}
"#;

pub const BLUR_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;
out vec4 frag_color;

uniform sampler2D u_tex;
uniform vec2 u_dir;

void main() {
    // Wide smooth separable 9-tap Gaussian using bilinear pair offsets (5 texture taps)
    vec3 acc = texture(u_tex, v_uv).rgb * 0.227027;
    acc += texture(u_tex, v_uv + u_dir * 1.384615).rgb * 0.316216;
    acc += texture(u_tex, v_uv - u_dir * 1.384615).rgb * 0.316216;
    acc += texture(u_tex, v_uv + u_dir * 3.230769).rgb * 0.070270;
    acc += texture(u_tex, v_uv - u_dir * 3.230769).rgb * 0.070270;
    frag_color = vec4(acc, 1.0);
}
"#;

pub const POST_FS: &str = r#"#version 300 es
precision highp float;

in vec2 v_uv;
out vec4 frag_color;

uniform sampler2D u_scene;
uniform sampler2D u_bloom;
uniform float u_bloom_strength;
uniform float u_exposure;
uniform float u_time;
uniform float u_vhs_fx;
uniform float u_sanity; // 0..100
uniform float u_danger; // 0..1
uniform float u_transition_fx; // 0..1 noclip level transition pulse
uniform vec2 u_resolution;

vec3 agx_default_contrast_approx(vec3 x) {
    vec3 x2 = x * x;
    vec3 x4 = x2 * x2;
    return 15.5 * x4 * x2
         - 40.14 * x4 * x
         + 31.96 * x4
         - 6.868 * x2 * x
         + 0.4298 * x2
         + 0.1191 * x
         - 0.00232;
}

vec3 agx_tonemap(vec3 val) {
    val = max(val, vec3(0.0));
    const mat3 agx_mat = mat3(
        0.842479062253094, 0.0423282422610123, 0.0423756549057051,
        0.0784335999999992, 0.878468636469772, 0.0784336,
        0.0792237451477643, 0.0791661274605434, 0.879142973793104
    );
    const mat3 agx_mat_inv = mat3(
        1.19687900512017, -0.0528968517574562, -0.0529716355144438,
        -0.0980208811401368, 1.15190312990417, -0.0980434501171241,
        -0.0990297440797205, -0.0989611768448433, 1.15107367264116
    );
    val = agx_mat * val;
    val = clamp(log2(max(val, vec3(1e-6))), -12.47393, 4.026069);
    val = (val + 12.47393) / 16.5;
    val = clamp(agx_default_contrast_approx(val), 0.0, 1.0);
    val = max(agx_mat_inv * val, vec3(0.0));
    val = pow(val, vec3(2.2));
    float luma = dot(val, vec3(0.2126, 0.7152, 0.0722));
    val = mix(vec3(luma), val, 1.16);
    return clamp(val, 0.0, 1.0);
}

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    float madness = clamp(1.0 - u_sanity / 100.0, 0.0, 1.0);
    float tr = clamp(u_transition_fx, 0.0, 1.0);
    // Serene calm-mode suppression keeps sanctuary levels (sanity > 92, danger < 0.04) razor clean
    float calm_damp = smoothstep(0.02, 0.14, madness + u_danger);
    float fx_scale = u_vhs_fx * mix(0.18, 1.0, calm_damp) * (0.28 + madness * 0.50 + u_danger * 0.90) + tr * 1.85;

    vec2 uv = v_uv;
    vec2 centered = uv - 0.5;
    float r2 = dot(centered, centered);

    // Subtle VHS barrel lens distortion with mild zoom-fit so edges never pull black pixels
    if (u_vhs_fx > 0.5 || tr > 0.01) {
        float k = 0.042 * mix(0.45, 1.0, calm_damp) + tr * 0.11;
        uv = 0.5 + centered * (1.0 - k * 0.5 + k * r2 * 2.1);
        centered = uv - 0.5;
        r2 = dot(centered, centered);
    }

    // Horizontal tracking glitch tears & tape drift (low sanity, danger, or active level transition)
    float glitch_snow = 0.0;
    if ((u_vhs_fx > 0.5 && (madness > 0.14 || u_danger > 0.10)) || tr > 0.01) {
        float stress = clamp(madness * 0.72 + u_danger + tr * 1.15, 0.0, 1.25);
        float wave_band = smoothstep(0.94 - tr * 0.25, 0.995, sin(uv.y * (5.2 + tr * 8.0) - u_time * (1.45 + tr * 6.0)));
        float tear_band = step(0.985 - tr * 0.14, sin(uv.y * 23.0 + floor(u_time * 11.0) * 7.3));
        uv.x += sin(uv.y * 92.0 + u_time * 18.0) * wave_band * (0.0022 + tr * 0.014) * stress;
        uv.x += (hash12(vec2(floor(uv.y * 64.0), floor(u_time * 24.0))) - 0.5) * (0.012 + tr * 0.025) * tear_band * stress;
        glitch_snow = (wave_band * 0.4 + tear_band * 0.9) * stress;
    }

    uv = clamp(uv, 0.001, 0.999);

    // Radial chromatic aberration (crisp VHS edge fringing + stronger RGB split during noclip transition)
    float ca = (0.00105 * fx_scale + tr * 0.0055) * (0.4 + r2 * 2.3);
    vec2 ca_off = centered * ca * 2.6;
    vec3 hdr;
    if (u_vhs_fx > 0.5 || tr > 0.01) {
        hdr.r = texture(u_scene, clamp(uv + ca_off, 0.001, 0.999)).r;
        hdr.g = texture(u_scene, uv).g;
        hdr.b = texture(u_scene, clamp(uv - ca_off, 0.001, 0.999)).b;
    } else {
        hdr = texture(u_scene, uv).rgb;
    }

    vec3 bloom = texture(u_bloom, uv).rgb;
    hdr += bloom * (u_bloom_strength + tr * 0.35);

    // Danger crimson edge pulse
    if (u_danger > 0.01) {
        float edge = smoothstep(0.24, 0.80, r2);
        float pulse = 0.62 + 0.38 * sin(u_time * 8.5);
        hdr += vec3(0.36, 0.024, 0.015) * edge * u_danger * pulse * 0.42;
    }

    // Dynamic gentle exposure breathing at extreme madness + brief transition exposure dip + AgX filmic tone map
    float dyn_exp = u_exposure * (1.0 - madness * 0.06 * (sin(u_time * 2.3) * 0.5 + 0.5));
    dyn_exp *= mix(1.0, 0.32, tr * tr);
    vec3 mapped = agx_tonemap(hdr * dyn_exp);

    // Subtle analog warmth / found-footage cast
    mapped = mix(mapped, mapped * vec3(1.015, 1.008, 0.975), u_vhs_fx * mix(0.15, 0.36, calm_damp));

    // Soft cinema vignette (deepens smoothly during level transition)
    float vig = 1.0 - smoothstep(0.26 - tr * 0.14, 0.96, r2) * mix(0.24, 0.48 + tr * 0.38, clamp(u_vhs_fx * (0.55 * calm_damp + u_danger * 0.45) + tr, 0.0, 1.0));
    mapped *= vig;

    // sRGB encode
    vec3 srgb = pow(clamp(mapped, 0.0, 1.0), vec3(1.0 / 2.2));

    // Delicate VHS scanline shimmer, animated film grain & occasional tracking static
    if (u_vhs_fx > 0.5 || tr > 0.01) {
        float scan = sin(uv.y * u_resolution.y * 1.15) * 0.010 * mix(0.25, 1.0, max(calm_damp, tr));
        float noise_val = hash12(uv * u_resolution + fract(u_time * 37.0) * 213.0) - 0.5;
        float grain_amp = mix(0.008, 0.026, calm_damp) + madness * 0.020 + u_danger * 0.032 + tr * 0.085;
        srgb += vec3(noise_val * grain_amp - scan);
        if (glitch_snow > 0.01) {
            float snow = hash12(vec2(uv.x * 220.0 + u_time * 43.0, uv.y * 90.0));
            srgb = mix(srgb, vec3(snow * 0.85), clamp(glitch_snow * 0.14 + tr * 0.22, 0.0, 0.55));
        }
    }

    frag_color = vec4(clamp(srgb, 0.0, 1.0), 1.0);
}
"#;

pub unsafe fn compile_program(
    gl: &glow::Context,
    vs_src: &str,
    fs_src: &str,
    label: &str,
) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        let vs = compile_shader(gl, glow::VERTEX_SHADER, vs_src, label)?;
        let fs = compile_shader(gl, glow::FRAGMENT_SHADER, fs_src, label)?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.link_program(program);
        gl.detach_shader(program, vs);
        gl.detach_shader(program, fs);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(format!("program link error ({label}): {log}"));
        }
        Ok(program)
    }
}

unsafe fn compile_shader(
    gl: &glow::Context,
    kind: u32,
    src: &str,
    label: &str,
) -> Result<glow::Shader, String> {
    unsafe {
        let shader = gl.create_shader(kind)?;
        gl.shader_source(shader, src);
        gl.compile_shader(shader);
        if !gl.get_shader_compile_status(shader) {
            let log = gl.get_shader_info_log(shader);
            gl.delete_shader(shader);
            let st = if kind == glow::VERTEX_SHADER { "VS" } else { "FS" };
            return Err(format!("shader compile error ({label} {st}): {log}"));
        }
        Ok(shader)
    }
}

pub struct SceneUniforms {
    pub view_proj: Option<glow::UniformLocation>,
    pub model: Option<glow::UniformLocation>,
    pub normal_mat: Option<glow::UniformLocation>,
    pub uv_scale: Option<glow::UniformLocation>,
    pub uv_offset: Option<glow::UniformLocation>,
    pub albedo: Option<glow::UniformLocation>,
    pub normal: Option<glow::UniformLocation>,
    pub orm: Option<glow::UniformLocation>,
    pub cam_pos: Option<glow::UniformLocation>,
    pub time: Option<glow::UniformLocation>,
    pub fog_color: Option<glow::UniformLocation>,
    pub fog_density: Option<glow::UniformLocation>,
    pub ambient_color: Option<glow::UniformLocation>,
    pub tint: Option<glow::UniformLocation>,
    pub emissive_color: Option<glow::UniformLocation>,
    pub emissive_strength: Option<glow::UniformLocation>,
    pub alpha: Option<glow::UniformLocation>,
    pub use_vertex_color: Option<glow::UniformLocation>,
    pub roughness_override: Option<glow::UniformLocation>,
    pub metalness_override: Option<glow::UniformLocation>,
    pub unlit: Option<glow::UniformLocation>,
    pub is_pool_tile: Option<glow::UniformLocation>,
    pub is_wet_floor: Option<glow::UniformLocation>,
    pub normal_strength: Option<glow::UniformLocation>,
    pub apply_tonemap: Option<glow::UniformLocation>,
    pub exposure: Option<glow::UniformLocation>,
    // v2.0 optional enhancements
    pub sky_tint: Option<glow::UniformLocation>,
    pub tint_override: Option<glow::UniformLocation>,
    pub parallax_strength: Option<glow::UniformLocation>,
    pub is_outdoor: Option<glow::UniformLocation>,
    // Lighting
    pub flash_pos: Option<glow::UniformLocation>,
    pub flash_dir: Option<glow::UniformLocation>,
    pub flash_color: Option<glow::UniformLocation>,
    pub flash_intensity: Option<glow::UniformLocation>,
    pub num_lights: Option<glow::UniformLocation>,
    pub light_pos: [Option<glow::UniformLocation>; 8],
    pub light_color: [Option<glow::UniformLocation>; 8],
    pub num_flares: Option<glow::UniformLocation>,
    pub flare_pos: [Option<glow::UniformLocation>; 4],
    pub flare_color: [Option<glow::UniformLocation>; 4],
}

impl SceneUniforms {
    pub unsafe fn load(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            let loc = |n: &str| gl.get_uniform_location(p, n);
            let light_pos = std::array::from_fn(|i| loc(&format!("u_light_pos[{i}]")));
            let light_color = std::array::from_fn(|i| loc(&format!("u_light_color[{i}]")));
            let flare_pos = std::array::from_fn(|i| loc(&format!("u_flare_pos[{i}]")));
            let flare_color = std::array::from_fn(|i| loc(&format!("u_flare_color[{i}]")));
            Self {
                view_proj: loc("u_view_proj"),
                model: loc("u_model"),
                normal_mat: loc("u_normal_mat"),
                uv_scale: loc("u_uv_scale"),
                uv_offset: loc("u_uv_offset"),
                albedo: loc("u_albedo"),
                normal: loc("u_normal"),
                orm: loc("u_orm"),
                cam_pos: loc("u_cam_pos"),
                time: loc("u_time"),
                fog_color: loc("u_fog_color"),
                fog_density: loc("u_fog_density"),
                ambient_color: loc("u_ambient_color"),
                tint: loc("u_tint"),
                emissive_color: loc("u_emissive_color"),
                emissive_strength: loc("u_emissive_strength"),
                alpha: loc("u_alpha"),
                use_vertex_color: loc("u_use_vertex_color"),
                roughness_override: loc("u_roughness_override"),
                metalness_override: loc("u_metalness_override"),
                unlit: loc("u_unlit"),
                is_pool_tile: loc("u_is_pool_tile"),
                is_wet_floor: loc("u_is_wet_floor"),
                normal_strength: loc("u_normal_strength"),
                apply_tonemap: loc("u_apply_tonemap"),
                exposure: loc("u_exposure"),
                sky_tint: loc("u_sky_tint"),
                tint_override: loc("u_tint_override"),
                parallax_strength: loc("u_parallax_strength"),
                is_outdoor: loc("u_is_outdoor"),
                flash_pos: loc("u_flash_pos"),
                flash_dir: loc("u_flash_dir"),
                flash_color: loc("u_flash_color"),
                flash_intensity: loc("u_flash_intensity"),
                num_lights: loc("u_num_lights"),
                light_pos,
                light_color,
                num_flares: loc("u_num_flares"),
                flare_pos,
                flare_color,
            }
        }
    }
}

pub struct WaterUniforms {
    pub view_proj: Option<glow::UniformLocation>,
    pub cam_pos: Option<glow::UniformLocation>,
    pub time: Option<glow::UniformLocation>,
    pub fog_color: Option<glow::UniformLocation>,
    pub fog_density: Option<glow::UniformLocation>,
    pub flash_pos: Option<glow::UniformLocation>,
    pub flash_dir: Option<glow::UniformLocation>,
    pub flash_intensity: Option<glow::UniformLocation>,
    pub num_lights: Option<glow::UniformLocation>,
    pub light_pos: [Option<glow::UniformLocation>; 8],
    pub light_color: [Option<glow::UniformLocation>; 8],
    pub apply_tonemap: Option<glow::UniformLocation>,
    pub exposure: Option<glow::UniformLocation>,
    // v2.0 optional enhancements
    pub water_tint: Option<glow::UniformLocation>,
    pub sky_tint: Option<glow::UniformLocation>,
}

impl WaterUniforms {
    pub unsafe fn load(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            let loc = |n: &str| gl.get_uniform_location(p, n);
            Self {
                view_proj: loc("u_view_proj"),
                cam_pos: loc("u_cam_pos"),
                time: loc("u_time"),
                fog_color: loc("u_fog_color"),
                fog_density: loc("u_fog_density"),
                flash_pos: loc("u_flash_pos"),
                flash_dir: loc("u_flash_dir"),
                flash_intensity: loc("u_flash_intensity"),
                num_lights: loc("u_num_lights"),
                light_pos: std::array::from_fn(|i| loc(&format!("u_light_pos[{i}]"))),
                light_color: std::array::from_fn(|i| loc(&format!("u_light_color[{i}]"))),
                apply_tonemap: loc("u_apply_tonemap"),
                exposure: loc("u_exposure"),
                water_tint: loc("u_water_tint"),
                sky_tint: loc("u_sky_tint"),
            }
        }
    }
}

pub struct VolUniforms {
    pub view_proj: Option<glow::UniformLocation>,
    pub model: Option<glow::UniformLocation>,
    pub normal_mat: Option<glow::UniformLocation>,
    pub cam_pos: Option<glow::UniformLocation>,
    pub color: Option<glow::UniformLocation>,
    pub opacity: Option<glow::UniformLocation>,
    pub time: Option<glow::UniformLocation>,
    pub edge_power: Option<glow::UniformLocation>,
    pub fog_density: Option<glow::UniformLocation>,
}

impl VolUniforms {
    pub unsafe fn load(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            let loc = |n: &str| gl.get_uniform_location(p, n);
            Self {
                view_proj: loc("u_view_proj"),
                model: loc("u_model"),
                normal_mat: loc("u_normal_mat"),
                cam_pos: loc("u_cam_pos"),
                color: loc("u_color"),
                opacity: loc("u_opacity"),
                time: loc("u_time"),
                edge_power: loc("u_edge_power"),
                fog_density: loc("u_fog_density"),
            }
        }
    }
}

pub struct SkyUniforms {
    pub cam_fwd: Option<glow::UniformLocation>,
    pub cam_right: Option<glow::UniformLocation>,
    pub cam_up: Option<glow::UniformLocation>,
    pub tan_half_fov: Option<glow::UniformLocation>,
    pub aspect: Option<glow::UniformLocation>,
    pub time: Option<glow::UniformLocation>,
    pub sky_style: Option<glow::UniformLocation>,
    pub fog_color: Option<glow::UniformLocation>,
    pub sky_zenith: Option<glow::UniformLocation>,
    pub sky_horizon: Option<glow::UniformLocation>,
    pub exposure: Option<glow::UniformLocation>,
    pub apply_tonemap: Option<glow::UniformLocation>,
}

impl SkyUniforms {
    pub unsafe fn load(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            let loc = |n: &str| gl.get_uniform_location(p, n);
            Self {
                cam_fwd: loc("u_cam_fwd"),
                cam_right: loc("u_cam_right"),
                cam_up: loc("u_cam_up"),
                tan_half_fov: loc("u_tan_half_fov"),
                aspect: loc("u_aspect"),
                time: loc("u_time"),
                sky_style: loc("u_sky_style"),
                fog_color: loc("u_fog_color"),
                sky_zenith: loc("u_sky_zenith"),
                sky_horizon: loc("u_sky_horizon"),
                exposure: loc("u_exposure"),
                apply_tonemap: loc("u_apply_tonemap"),
            }
        }
    }
}

pub struct ParticleUniforms {
    pub view_proj: Option<glow::UniformLocation>,
    pub cam_pos: Option<glow::UniformLocation>,
    pub cam_right: Option<glow::UniformLocation>,
    pub cam_up: Option<glow::UniformLocation>,
    pub time: Option<glow::UniformLocation>,
    pub kind: Option<glow::UniformLocation>,
    pub ceiling_h: Option<glow::UniformLocation>,
    pub fog_density: Option<glow::UniformLocation>,
}

impl ParticleUniforms {
    pub unsafe fn load(gl: &glow::Context, p: glow::Program) -> Self {
        unsafe {
            let loc = |n: &str| gl.get_uniform_location(p, n);
            Self {
                view_proj: loc("u_view_proj"),
                cam_pos: loc("u_cam_pos"),
                cam_right: loc("u_cam_right"),
                cam_up: loc("u_cam_up"),
                time: loc("u_time"),
                kind: loc("u_kind"),
                ceiling_h: loc("u_ceiling_h"),
                fog_density: loc("u_fog_density"),
            }
        }
    }
}
