//! Headless CPU cost of one scene tick, with synthetic scenes that each lean on one part of
//! the renderer. No window, no wallpaper, no files: safe to run on any desktop.
//!
//! ```text
//! cargo run --release -p frame-render --example frame_cost
//! ```
//!
//! Only the recording and submission of the frame are timed; the wait for the GPU happens
//! outside the measured span. The `hash` column covers the pixels of three frames rendered on a
//! single output, so two builds can be compared for identical output.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

use frame_pkg::{PkgArchive, build_synthetic_pkg, build_synthetic_tex_v3};
use frame_render::{GpuContext, GpuContextConfig, SceneAssetSource, SceneRenderer};

const WARMUP_TICKS: u32 = 60;
const TICKS: u32 = 2000;
const STEP: f32 = 1.0 / 30.0;
const VIEW_W: u32 = 320;
const VIEW_H: u32 = 180;

const LAYER_VERT: &str = r#"
uniform mat4 g_ModelViewProjectionMatrix;
attribute vec3 a_Position;
attribute vec2 a_TexCoord;
varying vec2 v_TexCoord;
void main() {
    gl_Position = mul(vec4(a_Position, 1.0), g_ModelViewProjectionMatrix);
    v_TexCoord = a_TexCoord;
}
"#;

const EFFECT_FRAG: &str = r#"
uniform sampler2D g_Texture0;
uniform float g_Time;
uniform vec4 g_Texture0Resolution;
uniform float g_Speed; // {"material":"speed","default":0.5}
uniform float g_Strength; // {"material":"strength","default":0.1}
uniform vec3 g_TintColor; // {"material":"tint","default":"1 1 1"}
uniform vec2 g_Direction; // {"material":"direction","default":"1 0"}
uniform float g_Phase; // {"material":"phase","default":0.0}
uniform float g_Scale; // {"material":"scale","default":1.0}
varying vec2 v_TexCoord;
void main() {
    vec2 uv = v_TexCoord;
    uv += g_Direction * sin(g_Time * g_Speed + g_Phase + uv.y * g_Scale) * g_Strength;
    vec4 c = texSample2D(g_Texture0, uv + g_Texture0Resolution.xy * 0.0);
    c.rgb = c.rgb * g_TintColor;
    gl_FragColor = c;
}
"#;

const MODEL: &str = r#"{"material":"materials/bg.json"}"#;
const MATERIAL: &str = r#"{"passes":[{"shader":"fallback_test","textures":["bg"]}]}"#;

fn scene(objects: &[String]) -> String {
    format!(
        r#"{{"general":{{"orthogonalprojection":{{"width":{VIEW_W},"height":{VIEW_H}}},"clearcolor":"0 0 0"}},"objects":[{}]}}"#,
        objects.join(",")
    )
}

/// Layers with an effect whose uniforms are mostly constants, as Workshop scenes have.
fn effects_scene() -> String {
    let objects: Vec<String> = (0..12)
        .map(|i| {
            let pass = format!(
                r#"{{"constantshadervalues":{{"speed":{},"strength":0.02,"tint":"0.9 0.8 0.7","direction":"0.6 0.8","phase":{},"scale":4.0}}}}"#,
                0.4 + 0.1 * f64::from(i),
                0.3 * f64::from(i),
            );
            format!(
                r#"{{"id":{i},"name":"Layer{i}","image":"models/bg.json","origin":"{} 90 0","size":"120 90","alpha":0.8,"effects":[{{"file":"effects/wave/effect.json","visible":true,"passes":[{pass}]}},{{"file":"effects/wave/effect.json","visible":true,"passes":[{pass}]}}]}}"#,
                20 + i * 24
            )
        })
        .collect();
    scene(&objects)
}

fn particles_scene() -> String {
    let objects: Vec<String> = (0..2)
        .map(|i| {
            format!(
                r#"{{"id":{},"name":"Dust{i}","particle":"particles/dust.json","origin":"{} 90 0","scale":"1 1 1","visible":true}}"#,
                50 + i,
                100 + i * 120
            )
        })
        .collect();
    scene(&objects)
}

/// Layers moved by SceneScript, one of them reading another layer.
fn scripts_scene() -> String {
    let objects: Vec<String> = (0..8)
        .map(|i| {
            format!(
                r#"{{"id":{i},"name":"Scripted{i}","image":"models/bg.json","size":"60 60","origin":{{"value":"{} 90 0","script":"export function update(v) {{ v.y = 90 + Math.sin(engine.runtime + {i}) * 20; return v; }}"}},"alpha":{{"value":0.7,"script":"export function update(v) {{ return 0.5 + 0.4 * Math.sin(engine.runtime * 2 + {i}); }}"}}}}"#,
                20 + i * 40
            )
        })
        .collect();
    scene(&objects)
}

const DUST: &str = r#"{
    "material": "materials/particle/dust.json",
    "maxcount": 1500,
    "starttime": 4,
    "emitter": [{ "name": "boxrandom", "origin": "0 0 0", "distancemin": "0 0 0", "distancemax": "90 60 0", "rate": 400 }],
    "initializer": [
        { "name": "lifetimerandom", "min": 3.0, "max": 5.0 },
        { "name": "sizerandom", "min": 1.0, "max": 3.0 },
        { "name": "colorrandom", "min": "128 200 255", "max": "255 255 255" },
        { "name": "velocityrandom", "min": "-6 -6 0", "max": "6 6 0" }
    ],
    "operator": [
        { "name": "movement", "drag": 0.1, "gravity": "0 -4 0" },
        { "name": "alphafade", "fadeintime": 0.2, "fadeouttime": 0.8 },
        { "name": "sizechange", "starttime": 0.0, "endtime": 1.0, "startvalue": 1.0, "endvalue": 0.4 },
        { "name": "turbulence", "speedmin": 12.0, "scale": 0.02, "timescale": 0.8 },
        { "name": "oscillatealpha", "frequencymin": 0.5, "frequencymax": 2.0, "scalemin": 0.4, "scalemax": 1.0 }
    ],
    "renderer": [{ "name": "sprite" }]
}"#;

fn load(gpu: &GpuContext, scene_json: &str) -> SceneRenderer {
    let texture = build_synthetic_tex_v3(
        0,
        0,
        4,
        4,
        4,
        4,
        -1,
        false,
        &[90u8, 140, 200, 255].repeat(16),
    );
    let mask = build_synthetic_tex_v3(9, 0, 4, 4, 4, 4, -1, false, &[255u8; 16]);
    let pkg = build_synthetic_pkg(
        "PKGV0002",
        &[
            ("scene.json", scene_json.as_bytes()),
            ("models/bg.json", MODEL.as_bytes()),
            ("materials/bg.json", MATERIAL.as_bytes()),
            ("materials/bg.tex", &texture),
            (
                "effects/wave/effect.json",
                br#"{"passes":[{"material":"materials/effects/wave.json"}]}"#,
            ),
            (
                "materials/effects/wave.json",
                br#"{"passes":[{"shader":"effects/wave"}]}"#,
            ),
            ("shaders/effects/wave.vert", LAYER_VERT.as_bytes()),
            ("shaders/effects/wave.frag", EFFECT_FRAG.as_bytes()),
            ("particles/dust.json", DUST.as_bytes()),
            (
                "materials/particle/dust.json",
                br#"{"passes":[{"blending":"additive","textures":["particle/dust"]}]}"#,
            ),
            ("materials/particle/dust.tex", &mask),
        ],
    );
    let pkg = PkgArchive::from_bytes(pkg).expect("synthetic package");
    let assets = SceneAssetSource::from_parts(Some(pkg), None, None);
    SceneRenderer::load_offscreen(gpu, &assets).expect("load scene")
}

fn target(gpu: &GpuContext) -> wgpu::TextureView {
    gpu.device()
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("frame-cost-target"),
            size: wgpu::Extent3d {
                width: VIEW_W,
                height: VIEW_H,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

/// Microseconds per tick painting `outputs` views each tick: the 10th percentile, which other
/// programs using the computer barely move.
fn tick_cost(gpu: &GpuContext, scene_json: &str, outputs: usize) -> f64 {
    let renderer = load(gpu, scene_json);
    let views: Vec<_> = (0..outputs).map(|_| target(gpu)).collect();
    let mut time = 0.0f32;
    let mut tick = |renderer: &SceneRenderer| -> Duration {
        time += STEP;
        let start = Instant::now();
        for (output, view) in views.iter().enumerate() {
            if output == 0 {
                renderer.render_to_view(gpu, view, VIEW_W, VIEW_H, time, None);
            } else {
                renderer.repeat_to_view(gpu, &views[0], view, VIEW_W, VIEW_H, None, output);
            }
        }
        let spent = start.elapsed();
        gpu.wait_idle();
        spent
    };
    for _ in 0..WARMUP_TICKS {
        tick(&renderer);
    }
    let mut ticks: Vec<Duration> = (0..TICKS).map(|_| tick(&renderer)).collect();
    ticks.sort_unstable();
    ticks[ticks.len() / 10].as_secs_f64() * 1e6
}

fn pixel_hash(gpu: &GpuContext, scene_json: &str) -> u64 {
    let renderer = load(gpu, scene_json);
    let mut hasher = DefaultHasher::new();
    for tick in 1..=90u32 {
        let pixels = renderer
            .render_to_rgba(gpu, VIEW_W, VIEW_H, tick as f32 * STEP, None)
            .expect("read back frame");
        if tick % 30 == 0 {
            pixels.hash(&mut hasher);
        }
    }
    hasher.finish()
}

fn main() {
    let only = std::env::args().nth(1);
    let config = GpuContextConfig::default();
    let gpu = GpuContext::new(GpuContext::create_instance(config), None, config)
        .expect("headless GPU context");
    println!("adapter: {}", gpu.summary().name);
    println!(
        "{:<11}{:>14}{:>14}   hash",
        "scene", "1 output us", "3 outputs us"
    );
    for (name, json) in [
        ("effects", effects_scene()),
        ("particles", particles_scene()),
        ("scripts", scripts_scene()),
    ] {
        if only.as_deref().is_some_and(|only| only != name) {
            continue;
        }
        println!(
            "{name:<11}{:>14.1}{:>14.1}   {:016x}",
            tick_cost(&gpu, &json, 1),
            tick_cost(&gpu, &json, 3),
            pixel_hash(&gpu, &json)
        );
    }
}
