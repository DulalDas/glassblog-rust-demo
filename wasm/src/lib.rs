//! Glass Deck physics core, compiled to WebAssembly (plain C-ABI, no wasm-bindgen).
//! Rust owns: swipe spring + inertia + rubber-band, depth sorting, tilt spring,
//! moving-light spring, and every card's 3D matrix. JS only forwards input and
//! writes the numbers Rust produces into CSS.
pub const STRIDE: usize = 24; // 0..16 matrix3d, 16 opacity, 17 z-index, 18 light x %, 19 light y %, 20 focus 0..1

struct S {
    n: usize, cw: f32, step: f32,
    pos: f32, vel: f32, target: f32,
    dragging: bool, drag0: f32, prev: f32,
    tilt: [f32; 2], tilt_v: [f32; 2], tilt_t: [f32; 2],
    light: [f32; 2], light_v: [f32; 2], light_t: [f32; 2],
    out: Vec<f32>, last_t: f32,
}
static mut ST: Option<S> = None;
fn st() -> &'static mut S {
    #[allow(static_mut_refs)]
    unsafe { ST.as_mut().unwrap() }
}

#[no_mangle]
pub extern "C" fn init(n: u32, card_w: f32) {
    let n = n as usize;
    unsafe { ST = Some(S {
        n, cw: card_w, step: card_w * 0.8,
        pos: 0.0, vel: 0.0, target: 0.0, dragging: false, drag0: 0.0, prev: 0.0,
        tilt: [0.0; 2], tilt_v: [0.0; 2], tilt_t: [0.0; 2],
        light: [0.5, 0.3], light_v: [0.0; 2], light_t: [0.5, 0.3],
        out: vec![0.0; n * STRIDE], last_t: 0.0,
    }); }
}
#[no_mangle] pub extern "C" fn set_size(card_w: f32) { let s = st(); s.cw = card_w; s.step = card_w * 0.8; }
#[no_mangle] pub extern "C" fn out_ptr() -> *const f32 { st().out.as_ptr() }
#[no_mangle] pub extern "C" fn active() -> u32 { st().pos.round().clamp(0.0, (st().n - 1) as f32) as u32 }
#[no_mangle] pub extern "C" fn position() -> f32 { st().pos }

#[no_mangle] pub extern "C" fn drag_start() { let s = st(); s.dragging = true; s.drag0 = s.pos; s.prev = s.pos; s.vel = 0.0; }
#[no_mangle] pub extern "C" fn drag_move(dx: f32) {
    let s = st();
    if !s.dragging { return; }
    let raw = s.drag0 - dx / s.step;
    let max = (s.n - 1) as f32;
    // rubber band past the ends
    s.pos = if raw < 0.0 { raw * 0.3 } else if raw > max { max + (raw - max) * 0.3 } else { raw };
}
#[no_mangle] pub extern "C" fn drag_end() {
    let s = st();
    s.dragging = false;
    let max = (s.n - 1) as f32;
    s.target = (s.pos + s.vel * 0.2).round().clamp(0.0, max); // inertia decides how far it flies
}
#[no_mangle] pub extern "C" fn goto_card(i: u32) { let s = st(); s.target = (i as f32).min((s.n - 1) as f32); s.dragging = false; }
/// tilt in -1..1 (finger offset from card centre, or phone gyro)
#[no_mangle] pub extern "C" fn set_tilt(x: f32, y: f32) { let s = st(); s.tilt_t = [x.clamp(-1.0, 1.0), y.clamp(-1.0, 1.0)]; }
/// light target in 0..1 screen space
#[no_mangle] pub extern "C" fn set_light(x: f32, y: f32) { let s = st(); s.light_t = [x, y]; }

fn spring(p: &mut f32, v: &mut f32, target: f32, k: f32, c: f32, dt: f32) {
    let a = k * (target - *p) - c * *v;
    *v += a * dt;
    *p += *v * dt;
}

#[no_mangle]
pub extern "C" fn update(t: f32, idle_light: u32) {
    let s = st();
    let dt = (t - s.last_t).clamp(0.0, 0.034);
    s.last_t = t;
    if dt <= 0.0 { return; }
    if s.dragging {
        let inst = (s.pos - s.prev) / dt;
        s.vel = s.vel * 0.6 + inst * 0.4;
        s.prev = s.pos;
    } else {
        for _ in 0..2 {
            let h = dt / 2.0;
            let (mut p, mut v) = (s.pos, s.vel);
            spring(&mut p, &mut v, s.target, 140.0, 19.0, h);
            s.pos = p; s.vel = v;
        }
    }
    for k in 0..2 {
        let (mut p, mut v) = (s.tilt[k], s.tilt_v[k]);
        spring(&mut p, &mut v, s.tilt_t[k], 90.0, 14.0, dt);
        s.tilt[k] = p; s.tilt_v[k] = v;
        let lt = if idle_light == 1 {
            // slow drift so the light is alive without input
            if k == 0 { 0.5 + 0.28 * (t * 0.45).sin() } else { 0.3 + 0.18 * (t * 0.33).cos() }
        } else { s.light_t[k] };
        let (mut p, mut v) = (s.light[k], s.light_v[k]);
        spring(&mut p, &mut v, lt, 40.0, 10.0, dt);
        s.light[k] = p; s.light_v[k] = v;
    }
    // depth sort: farthest from the front is drawn first
    let n = s.n;
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| {
        let da = (a as f32 - s.pos).abs();
        let db = (b as f32 - s.pos).abs();
        db.partial_cmp(&da).unwrap()
    });
    let cw = s.cw;
    for (rank, &i) in order.iter().enumerate() {
        let d = i as f32 - s.pos;
        let ad = d.abs();
        let focus = (1.0 - ad).max(0.0);
        let near = 1.0 / (1.0 + ad * 2.0);
        let x = cw * 0.74 * d.clamp(-2.4, 2.4) + if ad > 2.4 { cw * 0.4 * d.signum() * (ad - 2.4) } else { 0.0 };
        let z = -ad.min(3.0) * cw * 0.34;
        let ry = -d.clamp(-1.3, 1.3) * 0.62 + s.tilt[0] * 0.32 * near;
        let rx = -s.tilt[1] * 0.26 * near;
        let sc = 1.0 - 0.07 * ad.min(3.0);
        let (sy, cy) = ry.sin_cos();
        let (sx, cx) = rx.sin_cos();
        // M = T(x,0,z) * Ry * Rx * S, column-major (CSS matrix3d order)
        let m = [
            cy * sc,        sy * sx * sc,  -sy * cx * sc, 0.0,
            0.0,            cx * sc,       sx * sc,       0.0,
            sy * sc,        -cy * sx * sc, cy * cx * sc,  0.0,
            x,              0.0,           z,             1.0,
        ];
        let o = &mut s.out[i * STRIDE..(i + 1) * STRIDE];
        o[..16].copy_from_slice(&m);
        o[16] = (1.0 - 0.3 * ad).clamp(0.0, 1.0) * if ad > 3.2 { 0.0 } else { 1.0 };
        o[17] = rank as f32;
        // one light in the room: each card sees it from where it is, so it slides across cards as you swipe
        o[18] = 50.0 + (s.light[0] - 0.5) * 120.0 - d * 55.0;
        o[19] = 50.0 + (s.light[1] - 0.5) * 120.0 - s.tilt[1] * 15.0;
        o[20] = focus;
    }
}
