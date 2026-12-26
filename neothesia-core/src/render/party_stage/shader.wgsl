// Winter night race track: aurora plasma, snow, speed streaks and star bursts.

struct Stage {
    size: vec2<f32>,     // physical pixels
    horizon: f32,        // top of the keyboard, physical pixels
    time: f32,
    travel: f32,         // distance run so far, grows faster with energy
    energy: f32,         // 0..1, how well it goes
    gloom: f32,          // 0..1, how badly it goes
    scale: f32,
    pulse: f32,          // 1 right after a hit, fades quickly
    fever: f32,          // 0..1, long combo
    shake: f32,          // 1 right after a miss, fades quickly
    key_width: f32,      // physical pixels
    demo: vec4<f32>,     // position in bars, part, next part, progress of the change
    look: vec4<f32>,     // logical size of a pixel (0 = smooth), strength of the monitor effect
    scroll: vec4<f32>,   // number of letters, position in dots
    bursts: array<vec4<f32>, 24>, // x, age in seconds (< 0 = off), kind (0 hit, 1 miss), seed
    colors: array<vec4<f32>, 24>,
    held: array<vec4<f32>, 8>, // x, strength, kind (0 playing, 1 waiting for the player), seed
    text: array<vec4<u32>, 32>, // a byte for each letter, 0 is a space
    font: array<vec4<u32>, 32>, // 8 bytes for each letter, a byte is a column
}

@group(0) @binding(0)
var<uniform> stage: Stage;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}

@vertex
fn vs_main(@location(0) position: vec2<f32>) -> VertexOutput {
    var out: VertexOutput;
    out.position = vec4<f32>(position, 0.0, 1.0);
    return out;
}

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(0.1031, 0.1030));
    q += dot(q, q.yx + 33.33);
    return fract((q.x + q.y) * q.x * 7.13);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

fn rainbow(h: f32) -> vec3<f32> {
    return 0.5 + 0.5 * cos(6.2832 * (h + vec3<f32>(0.0, 0.33, 0.67)));
}

fn linear(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

fn plasma(p: vec2<f32>, t: f32) -> f32 {
    var v = sin(p.x * 3.0 + t);
    v += sin(p.y * 4.0 - t * 0.8);
    v += sin((p.x + p.y) * 3.5 + t * 0.6);
    let c = p + vec2<f32>(0.6 * sin(t * 0.4), 0.5 * cos(t * 0.5));
    v += sin(length(c) * 7.0 - t * 1.4);
    return v * 0.25;
}

fn ridge(x: f32, seed: f32) -> f32 {
    return noise(vec2<f32>(x, seed)) * 0.65 + noise(vec2<f32>(x * 2.3, seed + 7.0)) * 0.35;
}

@fragment
fn fs_stage(in: VertexOutput) -> @location(0) vec4<f32> {
    let h = stage.horizon;
    // y: 0 at the keyboard, 1 at the top; x keeps the aspect ratio
    let t = stage.time;
    var p = vec2<f32>((in.position.x - stage.size.x * 0.5) / h, 1.0 - in.position.y / h);
    // The whole world nods with every hit, and trembles a bit after a miss
    p.y = p.y * (1.0 - 0.035 * stage.pulse);
    p.x = p.x * (1.0 - 0.035 * stage.pulse) + 0.012 * stage.shake * sin(t * 55.0);
    let e = stage.energy;

    // Sky and plasma aurora
    var col = mix(vec3<f32>(0.10, 0.06, 0.26), vec3<f32>(0.02, 0.02, 0.10), p.y);
    let warp = vec2<f32>(noise(p * 2.0 + t * 0.1), noise(p * 2.0 - t * 0.12 + 9.0));
    let v = plasma(p * 1.2 + warp * 0.7, t * (0.5 + e * 0.8));
    let band = smoothstep(0.1, 0.55, p.y) * (0.55 + 0.45 * sin(p.x * 5.0 + warp.x * 6.0 + t * 0.4));
    col += rainbow(v * 0.45 + p.x * 0.12 + t * 0.03) * band * (0.30 + 0.38 * e + 0.22 * stage.pulse);
    // Thin bright curtains inside the aurora
    let curtain = pow(0.5 + 0.5 * sin(p.x * 34.0 + warp.x * 14.0 + t * 0.9), 6.0);
    col += rainbow(v * 0.45 + p.x * 0.2 + 0.2) * band * curtain * 0.30 * smoothstep(0.2, 0.7, p.y);

    // Twinkling stars
    let cell = floor(in.position.xy / (26.0 * stage.scale));
    let r = hash(cell);
    let d = length(fract(in.position.xy / (26.0 * stage.scale)) - 0.5);
    col += vec3<f32>(step(0.93, r) * smoothstep(0.10, 0.0, d) * (0.5 + 0.5 * sin(t * 3.0 + r * 90.0)) * p.y);

    // Two rows of snowy mountains
    let far = 0.27 + 0.20 * ridge(p.x * 2.6 + stage.travel * 0.06, 3.0);
    let near = 0.17 + 0.17 * ridge(p.x * 3.6 + stage.travel * 0.18, 21.0);
    if p.y < far {
        let snow = smoothstep(far - 0.07, far - 0.01, p.y + 0.02 * noise(p * 40.0));
        col = mix(vec3<f32>(0.13, 0.12, 0.34), vec3<f32>(0.46, 0.50, 0.78), snow);
    }
    if p.y < near {
        let snow = smoothstep(near - 0.05, near - 0.01, p.y + 0.02 * noise(p * 50.0));
        col = mix(vec3<f32>(0.09, 0.08, 0.27), vec3<f32>(0.34, 0.38, 0.70), snow);
    }

    // Ice track in perspective, with glowing lanes rushing towards the player
    let edge = 0.17;
    if p.y < edge {
        let depth = 0.05 / (edge - p.y + 0.012);
        let lane = abs(fract(p.x * depth * 1.6 + 0.5) - 0.5) / depth;
        let bar = abs(fract(depth * 1.4 + stage.travel * 0.7) - 0.5);
        let near_fade = smoothstep(0.0, 0.10, edge - p.y);
        col = mix(vec3<f32>(0.16, 0.18, 0.46), vec3<f32>(0.05, 0.08, 0.28), near_fade);
        let glow = smoothstep(0.018, 0.0, lane) + smoothstep(0.09, 0.0, bar) * 0.8;
        col += rainbow(depth * 0.12 - t * 0.12 + 0.55) * glow * near_fade * (0.22 + 0.45 * e);
    }

    // Fever: light rays bursting from the vanishing point
    if stage.fever > 0.01 {
        let c = p - vec2<f32>(0.0, 0.17);
        let ang = atan2(c.y, c.x);
        let rays = pow(0.5 + 0.5 * sin(ang * 14.0 + t * 0.9), 5.0) + 0.6 * pow(0.5 + 0.5 * sin(ang * 23.0 - t * 1.3), 8.0);
        let hoops = smoothstep(0.06, 0.0, abs(fract(length(c) * 1.4 - stage.travel * 0.35) - 0.5));
        col += rainbow(ang * 0.32 + t * 0.12) * (rays * 0.32 + hoops * 0.16) * stage.fever * smoothstep(0.02, 0.5, length(c));
    }

    // Speed streaks
    let row = floor(in.position.y / (7.0 * stage.scale));
    let sr = hash(vec2<f32>(row, 5.0));
    let sx = fract(p.x * 0.35 + stage.travel * (0.25 + sr * 0.5) + sr * 17.0);
    let streak = step(0.90, sr) * smoothstep(0.75, 1.0, sx) * smoothstep(1.0, 0.995, sx);
    col += vec3<f32>(0.6, 0.9, 1.0) * streak * e * 0.55;

    // Snow, three layers
    for (var i = 1; i <= 3; i++) {
        let k = f32(i);
        let q = vec2<f32>(p.x + stage.travel * 0.03 * k + 0.02 * sin(t + p.y * 6.0), p.y + t * 0.035 * k) * (26.0 - 5.0 * k);
        let id = floor(q);
        let o = vec2<f32>(hash(id + k), hash(id + k * 13.0)) * 0.6 + 0.2;
        col += vec3<f32>(0.75, 0.85, 1.0) * smoothstep(0.05 + 0.015 * k, 0.0, length(fract(q) - o)) * step(0.6, hash(id + 31.0)) * 0.6;
    }

    // The professor brings a thunderstorm
    let storm = noise(p * 3.0 + vec2<f32>(t * 0.5, 0.0)) * smoothstep(0.35, 1.0, p.y);
    let grey = vec3<f32>(dot(col, vec3<f32>(0.3, 0.5, 0.2)));
    col = mix(col, grey * vec3<f32>(0.75, 0.55, 0.85) + vec3<f32>(0.20, 0.03, 0.12) * storm, stage.gloom * 0.8);
    // Soft slow lightning, no hard strobing
    col += vec3<f32>(0.35, 0.28, 0.5) * storm * stage.gloom * pow(0.5 + 0.5 * sin(t * 2.2), 12.0);

    return vec4<f32>(linear(col), 1.0);
}

fn fbm(p: vec2<f32>) -> f32 {
    return noise(p) * 0.55 + noise(p * 2.1 + 5.0) * 0.28 + noise(p * 4.3 + 11.0) * 0.17;
}

// Premultiplied "paint over": adds a layer on top of what is already there
fn over(base: vec4<f32>, color: vec3<f32>, a: f32) -> vec4<f32> {
    return vec4<f32>(color * a + base.rgb * (1.0 - a), a + base.a * (1.0 - a));
}

fn hit_effect(base: vec4<f32>, rel: vec2<f32>, a: f32, color: vec3<f32>, seed: f32, half_key: f32) -> vec4<f32> {
    var out = base;
    let fade = clamp(1.0 - a / 1.1, 0.0, 1.0);
    let hot = mix(color, vec3<f32>(1.0), 0.55);

    // Column of light above the key, and a flash running down the key itself
    let quick = exp(-a * 6.5);
    let beam_w = half_key * (0.55 + 0.6 * quick);
    let core = smoothstep(beam_w, beam_w * 0.25, abs(rel.x));
    if rel.y < 0.0 {
        out = over(out, hot, core * quick * smoothstep(-330.0, -20.0, rel.y) * 0.95);
    } else {
        let front = a * 700.0;
        out = over(out, hot, smoothstep(half_key, half_key * 0.7, abs(rel.x)) * quick * smoothstep(front + 60.0, front, rel.y) * 0.85);
    }

    // Impact flash and shockwaves
    let d = length(rel * vec2<f32>(1.0, 1.5));
    out = over(out, vec3<f32>(1.0, 0.98, 0.9), smoothstep(85.0, 0.0, d) * exp(-a * 11.0));
    let r = 250.0 * (1.0 - exp(-a * 4.0));
    out = over(out, hot, smoothstep(10.0 * fade + 1.0, 0.0, abs(d - r)) * fade * fade * 0.9);
    out = over(out, color, smoothstep(6.0, 0.0, abs(d - r * 0.62)) * fade * fade * 0.7);

    // Stars and confetti flying up and falling back
    for (var j = 0; j < 14; j++) {
        let r1 = hash(vec2<f32>(seed + 1.7, f32(j) * 3.1));
        let r2 = hash(vec2<f32>(f32(j) * 5.3 + 3.0, seed));
        let ang = 0.5 + (f32(j) + r1) / 14.0 * 2.14;
        let speed = 210.0 + 270.0 * r2;
        let q = rel - vec2<f32>(cos(ang) * speed * a, -sin(ang) * speed * a + 260.0 * a * a);
        if abs(q.x) > 18.0 || abs(q.y) > 18.0 { continue; }
        let tint = rainbow(r1 + seed * 0.1);
        if j % 3 == 0 {
            // Fluttering confetti
            let turn = a * (5.0 + 6.0 * r1) + r2 * 6.0;
            let k = vec2<f32>(q.x * cos(turn) + q.y * sin(turn), -q.x * sin(turn) + q.y * cos(turn));
            let half = vec2<f32>(7.0, 1.0 + 3.5 * abs(sin(a * 9.0 + r1 * 6.0)));
            let e = max(abs(k.x) - half.x, abs(k.y) - half.y);
            out = over(out, tint, smoothstep(1.0, 0.0, e) * smoothstep(0.0, 0.3, fade));
        } else {
            let star = length(q) / (0.80 + 0.20 * cos((atan2(q.y, q.x) + a * 5.0) * 5.0));
            let size = 11.0 + 6.0 * r1;
            out = over(out, mix(vec3<f32>(1.0, 0.86, 0.3), hot, 0.35), smoothstep(size, size - 2.5, star) * smoothstep(0.0, 0.3, fade));
        }
    }
    return out;
}

fn miss_effect(base: vec4<f32>, rel: vec2<f32>, a: f32, seed: f32, half_key: f32) -> vec4<f32> {
    var out = base;
    let life = a / 1.1;

    // Smoke puffs drifting up
    for (var j = 0; j < 6; j++) {
        let r1 = hash(vec2<f32>(seed + 2.3, f32(j) * 2.7));
        let at = vec2<f32>((r1 - 0.5) * 110.0 * (0.5 + a), -30.0 - a * (90.0 + 80.0 * hash(vec2<f32>(f32(j), seed))));
        let size = 14.0 + 34.0 * a + 10.0 * r1;
        let puff = smoothstep(size, size * 0.55, length(rel - at) + 7.0 * noise(rel * 0.08 + seed));
        out = over(out, mix(vec3<f32>(0.34, 0.30, 0.40), vec3<f32>(0.16, 0.14, 0.22), r1), puff * 0.75 * (1.0 - life));
    }

    // Flames licking the key
    let up = -rel.y / 150.0;
    if up > -0.12 && up < 1.3 {
        let lick = fbm(vec2<f32>(rel.x * 0.035 + seed, up * 3.0 - a * 4.2));
        let body = 1.0 - abs(rel.x) / (half_key * 1.9 * (1.0 - 0.45 * up));
        let heat = body + lick * 1.15 - up * 1.35 - 0.35 - life * life * 1.2;
        let flame = mix(vec3<f32>(0.92, 0.16, 0.08), vec3<f32>(1.0, 0.62, 0.10), smoothstep(0.05, 0.40, heat));
        out = over(out, mix(flame, vec3<f32>(1.0, 0.95, 0.60), smoothstep(0.40, 0.75, heat)), smoothstep(0.0, 0.10, heat) * smoothstep(-0.12, 0.0, up));
    }

    // Comic book "boom" star
    let c = rel - vec2<f32>(0.0, -46.0);
    let grow = (1.0 - exp(-a * 16.0)) * smoothstep(0.50, 0.30, a);
    if grow > 0.01 {
        let ang = atan2(c.y, c.x);
        let spikes = abs(fract(ang * 11.0 / 6.2832 + seed * 0.37) - 0.5) * 2.0;
        let edge = (50.0 + 34.0 * spikes) * grow;
        let l = length(c);
        out = over(out, vec3<f32>(0.11, 0.07, 0.20), smoothstep(edge + 7.0, edge + 5.0, l));
        out = over(out, vec3<f32>(1.0, 0.36, 0.10), smoothstep(edge + 1.0, edge - 1.0, l));
        out = over(out, vec3<f32>(1.0, 0.80, 0.18), smoothstep(edge * 0.72 + 1.0, edge * 0.72 - 1.0, l));
        out = over(out, vec3<f32>(1.0, 0.98, 0.82), smoothstep(edge * 0.40 + 1.0, edge * 0.40 - 1.0, l));
    }

    // Embers
    for (var j = 0; j < 10; j++) {
        let r1 = hash(vec2<f32>(seed + 4.1, f32(j) * 1.9));
        let r2 = hash(vec2<f32>(f32(j) * 2.9, seed + 8.0));
        let ang = 0.3 + r1 * 2.54;
        let at = vec2<f32>(cos(ang), -sin(ang)) * (170.0 + 260.0 * r2) * a + vec2<f32>(0.0, 330.0 * a * a);
        out = over(out, vec3<f32>(1.0, 0.55 + 0.4 * r2, 0.2), smoothstep(5.0, 2.0, length(rel - at)) * (1.0 - life));
    }
    return out;
}

// Everything that happens around the keys, drawn over the notes and the keyboard
@fragment
fn fs_bursts(in: VertexOutput) -> @location(0) vec4<f32> {
    let s = stage.scale;
    let half_key = stage.key_width * 0.5 / s;
    var out = vec4<f32>(0.0);

    for (var i = 0; i < 8; i++) {
        let k = stage.held[i];
        if k.y <= 0.0 { continue; }
        let rel = (in.position.xy - vec2<f32>(k.x, stage.horizon)) / s;
        if abs(rel.x) > 70.0 || rel.y < -170.0 { continue; }
        let color = vec3<f32>(1.0, 0.88, 0.45);
        if k.z > 0.5 {
            // Waiting for this key: a ring which keeps closing in on it
            let beat = fract(stage.time * 1.1);
            let ring = length(rel - vec2<f32>(0.0, 34.0));
            out = over(out, color, smoothstep(4.0, 1.0, abs(ring - half_key * (1.9 - 1.1 * beat))) * beat * 0.9);
        } else if rel.y < 0.0 {
            // Being played: a fountain of sparks
            let q = vec2<f32>(rel.x / 9.0, (rel.y + stage.time * 260.0) / 24.0);
            let id = floor(q);
            let o = fract(q) - vec2<f32>(0.2 + 0.6 * hash(id + k.w), 0.5);
            let spark = smoothstep(0.24, 0.0, length(o * vec2<f32>(1.0, 0.8))) * step(0.55, hash(id + 9.0));
            out = over(out, color, spark * smoothstep(-160.0, 0.0, rel.y) * smoothstep(half_key * 1.3, half_key * 0.4, abs(rel.x)) * k.y);
        }
    }

    for (var i = 0; i < 24; i++) {
        let b = stage.bursts[i];
        if b.y < 0.0 || b.y > 1.1 { continue; }
        let rel = (in.position.xy - vec2<f32>(b.x, stage.horizon)) / s;
        if abs(rel.x) > 330.0 || rel.y < -400.0 { continue; }
        if b.z < 0.5 {
            out = hit_effect(out, rel, b.y, stage.colors[i].rgb, b.w, half_key);
        } else {
            out = miss_effect(out, rel, b.y, b.w, half_key);
        }
    }

    if out.a < 0.003 { discard; }
    return vec4<f32>(linear(out.rgb / out.a), out.a);
}
