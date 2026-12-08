//! Scene core, compiled to WebAssembly. No wasm-bindgen: plain C-ABI exports.
//! Rust does: mesh generation (torus knot + sphere), spring physics for the
//! floating objects, and all model-matrix math. JS only calls WebGL.
use std::f32::consts::PI;

const ORBS: usize = 6;
pub const INSTANCES: usize = 1 + ORBS; // 0 = hero knot, 1.. = orbs

struct State {
    knot: Vec<f32>,   // pos(3)+normal(3) per vertex, triangles
    sphere: Vec<f32>,
    mats: [f32; INSTANCES * 16],
    pos: [[f32; 3]; INSTANCES],
    vel: [[f32; 3]; INSTANCES],
    home: [[f32; 3]; INSTANCES],
    scale: [f32; INSTANCES],
    last_t: f32,
}
static mut ST: Option<State> = None;

fn st() -> &'static mut State {
    #[allow(static_mut_refs)]
    unsafe { ST.as_mut().unwrap() }
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
fn norm(a: [f32; 3]) -> [f32; 3] {
    let l = (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt().max(1e-6);
    [a[0]/l, a[1]/l, a[2]/l]
}

fn knot_center(t: f32) -> [f32; 3] {
    let (p, q) = (2.0, 3.0);
    let r = (q * t).cos() + 2.0;
    [r * (p * t).cos() * 0.42, r * (p * t).sin() * 0.42, -(q * t).sin() * 0.42]
}

fn build_knot(u: usize, v: usize, radius: f32) -> Vec<f32> {
    let mut grid = Vec::with_capacity((u + 1) * (v + 1));
    for i in 0..=u {
        let t = i as f32 / u as f32 * 2.0 * PI;
        let c = knot_center(t);
        let c2 = knot_center(t + 0.01);
        let tan = norm(sub(c2, c));
        let b = norm(cross(tan, [c[0] + c2[0], c[1] + c2[1], c[2] + c2[2]]));
        let n = cross(b, tan);
        for j in 0..=v {
            let a = j as f32 / v as f32 * 2.0 * PI;
            let (s, co) = a.sin_cos();
            let nn = [n[0]*co + b[0]*s, n[1]*co + b[1]*s, n[2]*co + b[2]*s];
            grid.push([c[0] + nn[0]*radius, c[1] + nn[1]*radius, c[2] + nn[2]*radius, nn[0], nn[1], nn[2]]);
        }
    }
    let mut out = Vec::new();
    for i in 0..u {
        for j in 0..v {
            let a = i * (v + 1) + j;
            let b = (i + 1) * (v + 1) + j;
            for k in [a, b, a + 1, a + 1, b, b + 1] { out.extend_from_slice(&grid[k]); }
        }
    }
    out
}

fn build_sphere(seg: usize) -> Vec<f32> {
    let mut grid = Vec::new();
    for i in 0..=seg {
        let th = i as f32 / seg as f32 * PI;
        for j in 0..=seg * 2 {
            let ph = j as f32 / (seg * 2) as f32 * 2.0 * PI;
            let n = [th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()];
            grid.push([n[0], n[1], n[2], n[0], n[1], n[2]]);
        }
    }
    let w = seg * 2 + 1;
    let mut out = Vec::new();
    for i in 0..seg {
        for j in 0..seg * 2 {
            let a = i * w + j;
            let b = (i + 1) * w + j;
            for k in [a, b, a + 1, a + 1, b, b + 1] { out.extend_from_slice(&grid[k]); }
        }
    }
    out
}

#[no_mangle]
pub extern "C" fn init() {
    let home = [
        [0.0, 0.0, 0.0], [-2.6, 1.3, -1.0], [2.5, 1.0, -0.5], [-2.2, -1.5, 0.6],
        [2.4, -1.4, 0.2], [0.2, 2.1, -1.8], [-0.3, -2.2, -1.2],
    ];
    let scale = [1.0, 0.34, 0.26, 0.2, 0.3, 0.16, 0.22];
    let mut s = State {
        knot: build_knot(180, 28, 0.2),
        sphere: build_sphere(24),
        mats: [0.0; INSTANCES * 16],
        pos: home,
        vel: [[0.0; 3]; INSTANCES],
        home,
        scale,
        last_t: 0.0,
    };
    for i in 0..INSTANCES { s.pos[i][1] += 0.0; }
    unsafe { ST = Some(s); }
}

#[no_mangle] pub extern "C" fn instances() -> u32 { INSTANCES as u32 }
#[no_mangle] pub extern "C" fn knot_ptr() -> *const f32 { st().knot.as_ptr() }
#[no_mangle] pub extern "C" fn knot_verts() -> u32 { (st().knot.len() / 6) as u32 }
#[no_mangle] pub extern "C" fn sphere_ptr() -> *const f32 { st().sphere.as_ptr() }
#[no_mangle] pub extern "C" fn sphere_verts() -> u32 { (st().sphere.len() / 6) as u32 }
#[no_mangle] pub extern "C" fn mats_ptr() -> *const f32 { st().mats.as_ptr() }

/// Advance the scene. t = seconds, (px,py) = pointer / tilt in -1..1,
/// scroll = 0..1 page scroll. Spring physics pulls each orb toward its home
/// and the pointer pushes them away.
#[no_mangle]
pub extern "C" fn update(t: f32, px: f32, py: f32, scroll: f32) {
    let s = st();
    let dt = (t - s.last_t).clamp(0.0, 0.05);
    s.last_t = t;
    let pw = [px * 3.2, py * 2.2, 0.8];
    for i in 0..INSTANCES {
        if i == 0 { continue; }
        let h = s.home[i];
        let bob = [0.0, (t * 0.7 + i as f32 * 1.7).sin() * 0.25, (t * 0.5 + i as f32).cos() * 0.2];
        for k in 0..3 {
            let mut f = (h[k] + bob[k] - s.pos[i][k]) * 6.0 - s.vel[i][k] * 2.2;
            let d = s.pos[i][k] - pw[k];
            let d2 = (s.pos[i][0]-pw[0]).powi(2) + (s.pos[i][1]-pw[1]).powi(2) + 0.5;
            f += d / d2 * 3.0;
            s.vel[i][k] += f * dt;
        }
        for k in 0..3 { s.pos[i][k] += s.vel[i][k] * dt; }
    }
    for i in 0..INSTANCES {
        let (yaw, pitch, sc, p) = if i == 0 {
            (t * 0.35 + px * 0.6 + scroll * 3.0, 0.5 + py * 0.4 + t * 0.12, s.scale[0] * (1.0 - scroll * 0.35), [0.0, scroll * 1.2, 0.0])
        } else {
            (t * 0.4 + i as f32, t * 0.3, s.scale[i], s.pos[i])
        };
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        // M = T * Ry * Rx * S, column-major
        let m = &mut s.mats[i * 16..i * 16 + 16];
        m[0] = cy * sc;       m[1] = 0.0;      m[2] = -sy * sc;      m[3] = 0.0;
        m[4] = sy * sp * sc;  m[5] = cp * sc;  m[6] = cy * sp * sc;  m[7] = 0.0;
        m[8] = sy * cp * sc;  m[9] = -sp * sc; m[10] = cy * cp * sc; m[11] = 0.0;
        m[12] = p[0]; m[13] = p[1]; m[14] = p[2]; m[15] = 1.0;
    }
}
