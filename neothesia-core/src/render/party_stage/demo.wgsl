// Demoscene backdrops. Appended to shader.wgsl, shares its uniform and helpers.
// Every part gets `p` (x centered, y 0 at the keyboard and 1 at the top), and moves with the bars of the song.

const TAU: f32 = 6.28318;

fn rot(a: f32) -> mat2x2<f32> {
    return mat2x2<f32>(cos(a), -sin(a), sin(a), cos(a));
}

// 1 on the beat, assuming four of them in a bar
fn beat() -> f32 {
    return exp(-fract(stage.demo.x * 4.0) * 3.5);
}

fn stars(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = vec3<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let z = fract(f32(i) * 0.25 + t * 0.08);
        let q = p * mix(22.0, 2.0, z) + f32(i) * 17.3;
        let id = floor(q);
        let o = fract(q) - 0.2 - 0.6 * vec2<f32>(hash(id), hash(id + 7.0));
        let size = 0.05 + 0.08 * z;
        col += vec3<f32>(0.8, 0.9, 1.0) * smoothstep(size, 0.0, length(o)) * step(0.55, hash(id + 3.0)) * smoothstep(0.0, 0.3, z) * smoothstep(1.0, 0.8, z);
    }
    return col;
}

fn part_plasma(p: vec2<f32>, t: f32) -> vec3<f32> {
    let v = plasma(p * 1.5, t * 0.9) + 0.35 * sin(p.x * 9.0 + sin(p.y * 7.0 + t) * 2.0);
    let c = rainbow(v * 0.6 + t * 0.05);
    return c * (0.45 + 0.35 * sin(v * 14.0 + t * 2.0)) + vec3<f32>(0.05, 0.0, 0.1);
}

fn part_tunnel(p: vec2<f32>, t: f32) -> vec3<f32> {
    let c = p - vec2<f32>(0.35 * sin(t * 0.5), 0.55 + 0.15 * cos(t * 0.7));
    let r = length(c) + 0.001;
    let depth = 0.35 / r;
    let u = atan2(c.y, c.x) / TAU * 12.0 + sin(depth * 0.6 + t * 0.4) * 2.0;
    let v = depth * 3.0 + stage.demo.x * 4.0;
    let tile = floor(vec2<f32>(u, v));
    let edge = max(abs(fract(u) - 0.5), abs(fract(v) - 0.5)) * 2.0;
    let on = hash(tile - floor(tile / 12.0) * 12.0 + 3.0);
    var col = rainbow(tile.y * 0.06 + on * 0.25) * (0.25 + 0.75 * on);
    col = col * smoothstep(1.0, 0.86, edge) + rainbow(tile.y * 0.06 + 0.3) * smoothstep(0.86, 0.98, edge) * (0.25 + beat());
    return col * smoothstep(0.02, 0.45, r) * 1.1;
}

fn part_copper(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = stars(p - vec2<f32>(0.0, 0.5), t) + mix(vec3<f32>(0.10, 0.02, 0.22), vec3<f32>(0.0, 0.02, 0.10), p.y);
    for (var i = 0; i < 9; i++) {
        let k = f32(i);
        let y = 0.55 + 0.34 * sin(t * 1.3 + k * 0.42) * cos(t * 0.31 + k * 0.05);
        let d = abs(p.y - y) / (0.028 + 0.012 * beat());
        if d < 1.0 {
            // Round metal, the front ones cover the others
            let shine = sqrt(1.0 - d * d);
            col = rainbow(k * 0.11 + t * 0.07) * shine + vec3<f32>(pow(shine, 8.0) * 0.6);
        }
    }
    return col;
}

fn part_rotozoom(p: vec2<f32>, t: f32) -> vec3<f32> {
    let zoom = 34.0 + 24.0 * sin(t * 0.55) - 5.0 * beat();
    let q = rot(t * 0.35 + sin(t * 0.2)) * (p - vec2<f32>(0.0, 0.5)) * zoom + vec2<f32>(t * 6.0, t * 4.0);
    let cell = vec2<i32>(floor(q)) & vec2<i32>(63);
    let x = f32((cell.x ^ cell.y) & 63) / 63.0;
    return rainbow(x * 0.8 + t * 0.06) * (0.20 + 0.75 * x);
}

fn part_metaballs(p: vec2<f32>, t: f32) -> vec3<f32> {
    var field = 0.0;
    var tint = vec3<f32>(0.0);
    for (var i = 0; i < 7; i++) {
        let k = f32(i) * 1.7;
        let c = vec2<f32>(0.75 * sin(t * (0.5 + 0.07 * k) + k * 2.0), 0.55 + 0.33 * cos(t * (0.6 + 0.05 * k) + k));
        let q = p - c;
        let w = (0.0062 + 0.0022 * beat()) / (dot(q, q) + 0.0008);
        field += w;
        tint += rainbow(k * 0.12 + t * 0.05) * w;
    }
    let inside = smoothstep(0.95, 1.05, field);
    let rim = smoothstep(0.35, 0.0, abs(field - 1.05));
    let bands = 0.5 + 0.5 * sin(field * 26.0 - t * 5.0);
    let bg = vec3<f32>(0.03, 0.02, 0.10) + tint * 0.10 * bands * smoothstep(0.1, 0.9, field);
    return mix(bg, tint / field * (0.55 + 0.45 * smoothstep(1.0, 5.0, field)), inside) + vec3<f32>(rim * 0.55);
}

fn city_height(id: vec2<f32>) -> f32 {
    let wave = 0.5 + 0.5 * sin(id.x * 0.6 + stage.demo.x * 3.14) * cos(id.y * 0.5);
    return (0.15 + 1.5 * pow(hash(id + 11.0), 2.0) + 0.7 * wave * wave + 0.25 * beat()) * smoothstep(0.5, 3.0, abs(id.x + 0.5));
}

// Flight between blocks that jump with the beat
fn part_cubes(p: vec2<f32>, t: f32) -> vec3<f32> {
    var pos = vec3<f32>(0.5 + 0.6 * sin(t * 0.3), 1.45 + 0.35 * sin(t * 0.37), stage.demo.x * 5.0 + t * 0.3);
    var dir = normalize(vec3<f32>(p.x, p.y - 0.62, 1.05));
    let bank = rot(0.22 * sin(t * 0.3));
    dir = vec3<f32>(bank * dir.xy, dir.z);
    let origin = pos;

    // Walks from cell to cell, every one holds a single block
    var id = floor(pos.xz);
    let step_dir = sign(dir.xz);
    let inv = 1.0 / max(abs(dir.xz), vec2<f32>(0.0001));
    var side = (step_dir * (id - pos.xz) + step_dir * 0.5 + 0.5) * inv;
    var near = 0.0;
    var normal = vec3<f32>(0.0);
    var hit = -1.0;
    for (var i = 0; i < 44; i++) {
        let far = min(side.x, side.y);
        let h = city_height(id);
        let y_near = pos.y + dir.y * near;
        let to_top = (h - pos.y) / dir.y;
        if y_near < h {
            hit = near;
            break;
        }
        if dir.y < 0.0 && to_top < far {
            hit = to_top;
            normal = vec3<f32>(0.0, 1.0, 0.0);
            break;
        }
        near = far;
        if side.x < side.y {
            side.x += inv.x;
            id.x += step_dir.x;
            normal = vec3<f32>(-step_dir.x, 0.0, 0.0);
        } else {
            side.y += inv.y;
            id.y += step_dir.y;
            normal = vec3<f32>(0.0, 0.0, -step_dir.y);
        }
    }

    let glow = vec3<f32>(1.0, 0.42, 0.12) * pow(max(dir.z, 0.0), 8.0);
    let sky = mix(vec3<f32>(0.30, 0.09, 0.22), vec3<f32>(0.03, 0.03, 0.12), smoothstep(-0.05, 0.5, dir.y)) + glow * 0.35;
    if hit < 0.0 { return sky; }
    let at = origin + dir * hit;
    let light = 0.25 + 0.75 * max(dot(normal, normalize(vec3<f32>(0.4, 0.8, -0.5))), 0.0);
    let f = fract(at) - 0.5;
    let face = select(select(f.xy, f.zy, abs(normal.x) > 0.5), f.xz, normal.y > 0.5);
    let border = smoothstep(0.42, 0.49, max(abs(face.x), select(0.0, abs(face.y), normal.y > 0.5)));
    var col = mix(vec3<f32>(0.62, 0.66, 0.78), rainbow(hash(id) * 0.25 + stage.demo.x * 0.05), 0.35) * light;
    col += rainbow(hash(id + 5.0) * 0.3 + t * 0.04) * border * (0.35 + 0.9 * beat());
    // One block in a dozen is lit from the inside
    col += vec3<f32>(1.0, 0.45, 0.15) * step(0.92, hash(id + 23.0)) * (0.35 + 0.8 * beat());
    return mix(sky, col, exp(-hit * 0.085));
}

fn gyroid(q: vec3<f32>) -> f32 {
    return dot(sin(q), cos(q.yzx));
}

// Endless organic cave
fn part_cave(p: vec2<f32>, t: f32) -> vec3<f32> {
    let dir2 = rot(0.4 * sin(t * 0.17)) * vec2<f32>(p.x, p.y - 0.55);
    let dir = normalize(vec3<f32>(dir2, 0.8));
    let origin = vec3<f32>(0.0, 0.0, stage.demo.x * 2.6 + t * 0.35);
    var d = 0.05;
    var glow = 0.0;
    for (var i = 0; i < 46; i++) {
        let q = origin + dir * d;
        // Keeps a hole around the camera
        let shape = (gyroid(q * 2.2) + 0.55 + 0.25 * sin(q.z * 0.7)) / 4.4;
        let dist = max(shape, 0.32 - length(q.xy));
        glow += 0.012 / (0.02 + abs(dist));
        if dist < 0.003 * d || d > 9.0 { break; }
        d += dist * 0.85;
    }
    let q = origin + dir * d;
    let e = vec2<f32>(0.02, 0.0);
    let n = normalize(vec3<f32>(gyroid((q + e.xyy) * 2.2), gyroid((q + e.yxy) * 2.2), gyroid((q + e.yyx) * 2.2)) - gyroid(q * 2.2) + 0.0001);
    let light = 0.3 + 0.7 * max(dot(n, -dir), 0.0);
    let vein = pow(0.5 + 0.5 * sin(gyroid(q * 6.0) * 5.0 + stage.demo.x * TAU), 6.0);
    var col = mix(vec3<f32>(0.10, 0.28, 0.42), vec3<f32>(0.52, 0.16, 0.44), 0.5 + 0.5 * sin(q.z * 0.6)) * light;
    col += vec3<f32>(0.3, 1.0, 0.85) * vein * (0.25 + 0.6 * beat());
    return mix(vec3<f32>(0.02, 0.02, 0.07), col, exp(-d * 0.38)) + vec3<f32>(0.25, 0.45, 0.8) * glow * 0.012;
}

fn part_boing(p: vec2<f32>, t: f32) -> vec3<f32> {
    // Purple grid on the wall and on the floor
    var g = abs(fract(p * 9.0) - 0.5);
    if p.y < 0.16 {
        let z = 0.05 / (0.19 - p.y);
        g = abs(fract(vec2<f32>(p.x * z * 9.0 * 0.6, z * 6.0)) - 0.5);
    }
    var col = mix(vec3<f32>(0.40, 0.40, 0.44), vec3<f32>(0.55, 0.10, 0.60), smoothstep(0.455, 0.475, max(g.x, g.y)));

    let r = 0.21;
    let hop = abs(sin(stage.demo.x * TAU * 0.5));
    let c = vec2<f32>(0.55 * asin(sin(t * 0.6)) / 1.57, 0.24 + r * 0.6 + 0.44 * hop);
    let shadow = length((p - c - vec2<f32>(0.10, -0.03)) / r);
    col *= 1.0 - 0.45 * smoothstep(1.02, 0.96, shadow);
    let q = (p - c) / r;
    let l = dot(q, q);
    if l < 1.0 {
        let tilt = rot(0.28) * q;
        let n = vec3<f32>(tilt, sqrt(1.0 - l));
        let lon = atan2(n.x, n.z) / TAU * 16.0 + t * 2.0 * sign(cos(t * 0.6));
        let lat = asin(clamp(n.y, -1.0, 1.0)) / TAU * 16.0;
        let check = (i32(floor(lon)) + i32(floor(lat))) & 1;
        col = select(vec3<f32>(0.95), vec3<f32>(0.93, 0.08, 0.06), check == 0);
        col *= 0.45 + 0.6 * max(dot(vec3<f32>(q, n.z), normalize(vec3<f32>(-0.5, 0.6, 0.7))), 0.0);
    }
    return col;
}

// Sixteen hues with eight shades each, no other computer had them
fn part_atari(p: vec2<f32>, t: f32) -> vec3<f32> {
    let line = floor(p.y * 96.0);
    let hue = floor(line / 8.0 - t * 2.5);
    let shade = abs(fract(line / 8.0 - t * 2.5) - 0.5) * 2.0;
    let sky = smoothstep(0.30, 0.42, p.y);
    var col = rainbow(hue / 15.0) * (0.12 + 0.75 * floor((1.0 - shade) * 8.0) / 8.0) * sky;

    // Sun made of lines
    let c = p - vec2<f32>(0.0, 0.42);
    if length(c) < 0.24 + 0.012 * beat() {
        col = mix(vec3<f32>(1.0, 0.25, 0.20), vec3<f32>(1.0, 0.92, 0.35), floor(clamp(c.y * 3.0 + 0.4, 0.0, 1.0) * 8.0) / 8.0);
    }
    for (var i = 1; i <= 3; i++) {
        let k = f32(i);
        let x = floor((p.x + stage.demo.x * 0.10 * k) * 40.0) / 40.0;
        let h = 0.44 - 0.09 * k + 0.17 * floor(ridge(x * (3.0 + k), k * 9.0) * 14.0) / 14.0;
        if p.y < h {
            let snow = step(h - 0.022, p.y);
            col = mix(vec3<f32>(0.34, 0.20, 0.55), vec3<f32>(0.05, 0.16, 0.20), k / 3.0) + vec3<f32>(0.25) * snow;
        }
    }
    return col;
}

fn part_sunset_grid(p: vec2<f32>, t: f32) -> vec3<f32> {
    let floor_y = 0.36;
    var col = mix(vec3<f32>(0.55, 0.10, 0.42), vec3<f32>(0.04, 0.02, 0.18), smoothstep(floor_y, 1.0, p.y)) + stars(p - vec2<f32>(0.0, 0.5), t * 0.3) * smoothstep(0.5, 0.9, p.y);
    let c = p - vec2<f32>(0.0, 0.60);
    let r = 0.25 + 0.01 * beat();
    if length(c) < r {
        let gap = fract(c.y * 17.0 + t * 0.25);
        let cut = step(gap, clamp((0.10 - c.y) * 2.2, 0.0, 0.8));
        col = mix(mix(vec3<f32>(1.0, 0.18, 0.55), vec3<f32>(1.0, 0.85, 0.25), c.y * 2.0 + 0.5), col, cut);
    }
    col += vec3<f32>(1.0, 0.25, 0.55) * 0.28 * smoothstep(0.30, 0.0, abs(length(c) - r));
    let hill = floor_y + 0.13 * ridge(p.x * 4.0 + 3.0, 5.0) * smoothstep(0.15, 0.7, abs(p.x));
    if p.y < hill { col = mix(vec3<f32>(0.10, 0.03, 0.24), vec3<f32>(0.30, 0.85, 1.0), smoothstep(hill - 0.006, hill, p.y)); }
    if p.y < floor_y {
        let z = 0.09 / (floor_y - p.y + 0.004);
        let g = abs(fract(vec2<f32>(p.x * z * 3.0 + 0.5, z * 1.5 + stage.demo.x * 4.0)) - 0.5);
        let w = 0.018 * z + 0.012;
        let grid = smoothstep(w * 2.5, 0.0, 0.5 - g.x) + smoothstep(w * 2.5, 0.0, 0.5 - g.y);
        col = vec3<f32>(0.06, 0.01, 0.16) + vec3<f32>(0.95, 0.22, 0.90) * grid * (0.5 + 0.5 * beat()) * smoothstep(0.0, 0.08, floor_y - p.y);
    }
    return col;
}

// High noon that slowly turns into the evening
fn part_desert(p_in: vec2<f32>, t: f32) -> vec3<f32> {
    var p = p_in;
    p.x += 0.003 * sin(p.y * 90.0 + t * 5.0) * smoothstep(0.6, 0.4, p.y) * smoothstep(0.18, 0.3, p.y);
    let late = 0.5 - 0.5 * cos(stage.demo.x * 0.09);
    var col = mix(mix(vec3<f32>(1.0, 0.62, 0.22), vec3<f32>(0.95, 0.30, 0.12), late), mix(vec3<f32>(0.45, 0.45, 0.55), vec3<f32>(0.22, 0.07, 0.22), late), smoothstep(0.25, 1.0, p.y));
    let sun = p - vec2<f32>(-0.32, 0.78 - 0.34 * late);
    col += vec3<f32>(1.0, 0.7, 0.35) * 0.30 * smoothstep(0.7, 0.1, length(sun));
    col = mix(col, vec3<f32>(1.0, 0.93, 0.66), smoothstep(0.145, 0.138, length(sun)));

    // Two vultures, they have time
    for (var i = 0; i < 2; i++) {
        let k = f32(i);
        let c = p - vec2<f32>(0.35 + 0.22 * cos(t * 0.3 + k * 2.5), 0.80 + 0.06 * sin(t * 0.6 + k));
        let wing = abs(c.y - abs(c.x) * (0.55 + 0.30 * sin(t * 2.2 + k)));
        col = mix(col, vec3<f32>(0.12, 0.04, 0.06), smoothstep(0.007, 0.003, wing) * step(abs(c.x), 0.042));
    }

    // Mesas with flat tops
    for (var i = 1; i <= 3; i++) {
        let k = f32(i);
        let x = p.x * (1.0 + 0.5 * k) + stage.demo.x * 0.035 * k * k + k * 5.1;
        let mesa = smoothstep(0.50, 0.60, noise(vec2<f32>(x * 1.6, k)));
        let h = 0.36 - 0.075 * k + (0.24 - 0.04 * k) * mesa + 0.018 * noise(vec2<f32>(x * 9.0, k));
        if p.y < h {
            let layer = 0.86 + 0.14 * sin(p.y * 130.0 + noise(p * 9.0) * 1.5);
            col = mix(vec3<f32>(0.78, 0.32, 0.17), vec3<f32>(0.42, 0.15, 0.13), k / 3.0) * layer * (1.0 - 0.35 * late);
        }
    }
    // Cacti running past
    let cx = p.x + stage.demo.x * 0.28;
    let cid = floor(cx * 1.1);
    let q = vec2<f32>(fract(cx * 1.1) - 0.3 - 0.4 * hash(vec2<f32>(cid, 2.0)), p.y) / vec2<f32>(1.1, 1.0);
    let tall = 0.17 + 0.09 * hash(vec2<f32>(cid, 4.0));
    let trunk = max(abs(q.x) - 0.017, q.y - tall);
    let arm = min(max(abs(q.x - 0.045) - 0.011, abs(q.y - tall * 0.66) - 0.040), max(abs(q.x - 0.022) - 0.030, abs(q.y - tall * 0.5) - 0.010));
    let arm2 = min(max(abs(q.x + 0.048) - 0.011, abs(q.y - tall * 0.78) - 0.032), max(abs(q.x + 0.022) - 0.034, abs(q.y - tall * 0.63) - 0.010));
    if min(trunk, min(arm, arm2)) < 0.0 && hash(vec2<f32>(cid, 9.0)) > 0.3 { col = vec3<f32>(0.10, 0.07, 0.07); }
    // Dust in the wind
    return col + vec3<f32>(0.9, 0.6, 0.35) * 0.16 * fbm(vec2<f32>(p.x * 2.0 + t * 0.7, p.y * 9.0)) * smoothstep(0.4, 0.0, p.y);
}

fn part_campfire(p: vec2<f32>, t: f32) -> vec3<f32> {
    let flick = 0.85 + 0.15 * noise(vec2<f32>(t * 5.0, 1.0)) + 0.12 * beat();
    var col = mix(vec3<f32>(0.09, 0.07, 0.22), vec3<f32>(0.01, 0.02, 0.09), p.y);
    let id = floor(p * 34.0);
    col += vec3<f32>(step(0.93, hash(id)) * smoothstep(0.16, 0.0, length(fract(p * 34.0) - 0.5)) * (0.6 + 0.4 * sin(t * 2.0 + hash(id + 2.0) * 40.0)));
    // Milky Way and the Moon
    col += vec3<f32>(0.30, 0.26, 0.50) * 0.35 * fbm(p * 5.0) * smoothstep(0.30, 0.0, abs(p.y - 0.75 - p.x * 0.35));
    let moon = p - vec2<f32>(0.62, 0.80);
    col = mix(col, vec3<f32>(0.98, 0.95, 0.80), smoothstep(0.062, 0.058, length(moon)) * smoothstep(0.050, 0.056, length(moon - vec2<f32>(0.03, 0.015))));

    let c = p - vec2<f32>(0.0, 0.13);
    let warm = vec3<f32>(1.0, 0.45, 0.14) * flick;
    for (var i = 1; i <= 2; i++) {
        let k = f32(i);
        let x = p.x * (9.0 - 2.5 * k) + k * 3.3;
        let tree = floor(x);
        let tall = (0.26 + 0.24 * hash(vec2<f32>(tree, k))) * (0.75 + 0.25 * k) * smoothstep(0.1, 0.6, abs(p.x) + 0.2);
        let y = p.y - 0.10;
        // Branches get wider towards the ground
        let w = (1.0 - y / tall) * 0.46 * (0.72 + 0.28 * fract(-y * 22.0));
        if y < tall && abs(fract(x) - 0.5) < w { col = vec3<f32>(0.03, 0.07, 0.08) * k + warm * 0.12 / (0.6 + 4.0 * dot(c, c)); }
    }
    if p.y < 0.11 { col = vec3<f32>(0.05, 0.07, 0.05) + warm * 0.35 * exp(-abs(p.x) * 3.0) * (0.7 + 0.3 * noise(p * 70.0)); }
    col += warm * 0.35 * exp(-length(c) * 4.5);

    // Logs and the flame
    let up = (p.y - 0.09) / 0.36;
    for (var i = -1; i <= 1; i += 2) {
        let q = rot(f32(i) * 0.3) * (p - vec2<f32>(0.0, 0.085));
        if abs(q.x) < 0.12 && abs(q.y) < 0.016 { col = vec3<f32>(0.32, 0.15, 0.07) + warm * 0.25; }
    }
    if up > 0.0 && up < 1.4 {
        let lick = fbm(vec2<f32>(p.x * 9.0, up * 3.2 - t * 2.6));
        let heat = (1.0 - abs(p.x) / (0.13 * (1.0 - 0.5 * up))) + lick * 1.2 - up * 1.55 - 0.35 + 0.2 * stage.pulse;
        let flame = mix(vec3<f32>(0.90, 0.16, 0.05), vec3<f32>(1.0, 0.62, 0.12), smoothstep(0.05, 0.4, heat));
        col = mix(col, mix(flame, vec3<f32>(1.0, 0.95, 0.65), smoothstep(0.4, 0.8, heat)), smoothstep(0.0, 0.12, heat));
    }
    // Sparks
    for (var i = 0; i < 14; i++) {
        let k = f32(i);
        let life = fract(t * (0.16 + 0.10 * hash(vec2<f32>(k, 1.0))) + hash(vec2<f32>(k, 5.0)));
        let at = vec2<f32>((hash(vec2<f32>(k, 3.0)) - 0.5) * 0.16 + 0.06 * sin(life * 9.0 + k) * (1.0 + 2.0 * life), 0.2 + life * 0.8);
        col += vec3<f32>(1.0, 0.6, 0.2) * smoothstep(0.007, 0.0, length(p - at)) * (1.0 - life) * 1.4;
    }
    return col;
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    return length(p - a - ab * clamp(dot(p - a, ab) / dot(ab, ab), 0.0, 1.0));
}

fn corner(i: i32, t: f32, size: f32) -> vec2<f32> {
    var v = vec3<f32>(f32(i & 1), f32((i >> 1) & 1), f32((i >> 2) & 1)) * 2.0 - 1.0;
    let xy = rot(t * 0.7) * v.xy;
    let yz = rot(t * 0.9) * vec2<f32>(xy.y, v.z);
    let xz = rot(t * 0.5) * vec2<f32>(xy.x, yz.y);
    return vec2<f32>(xz.x, yz.x) * size / (3.4 + xz.y) + vec2<f32>(0.0, 0.55);
}

fn part_vectors(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = vec3<f32>(0.01, 0.02, 0.08) + stars(p - vec2<f32>(0.0, 0.55), t);
    if length(p - vec2<f32>(0.0, 0.55)) > 0.62 { return col; }
    for (var ghost = 0; ghost < 3; ghost++) {
        let g = f32(ghost);
        let time = t - g * 0.10;
        let size = 0.62 + 0.10 * beat() + 0.12 * sin(time * 0.6);
        var d = 1.0;
        var corners: array<vec2<f32>, 8>;
        for (var i = 0; i < 8; i++) { corners[i] = corner(i, time, size); }
        for (var i = 0; i < 7; i++) {
            for (var axis = 0u; axis < 3u; axis++) {
                let j = i | (1 << axis);
                if j != i { d = min(d, segment(p, corners[i], corners[j])); }
            }
        }
        col += rainbow(t * 0.08 + g * 0.12) * (smoothstep(0.007, 0.002, d) + 0.004 / (d + 0.012)) * (1.0 - 0.33 * g);
    }
    return col;
}

fn part_twister(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = part_plasma(p * 0.6, t * 0.4) * 0.28;
    let bend = 0.28 * sin(p.y * 2.2 + t * 0.8);
    let a = sin(p.y * 2.6 + t * 0.7) * 2.6 + t * 0.9;
    let r = 0.27 + 0.03 * beat();
    for (var i = 0; i < 4; i++) {
        let k = f32(i) * TAU / 4.0;
        let x0 = sin(a + k) * r + bend;
        let x1 = sin(a + k + TAU / 4.0) * r + bend;
        if x0 < x1 && p.x > x0 && p.x < x1 {
            let u = (p.x - x0) / (x1 - x0);
            let light = (x1 - x0) / (r * 1.42);
            let tile = (i32(floor(u * 4.0)) + i32(floor(p.y * 14.0 + t))) & 1;
            col = rainbow(f32(i) * 0.25 + 0.05) * (0.18 + 0.75 * light) * select(0.6, 1.0, tile == 0);
            col += vec3<f32>(0.5) * smoothstep(0.05, 0.0, min(u, 1.0 - u)) * light;
        }
    }
    return col;
}

fn part_black_hole(p: vec2<f32>, t: f32) -> vec3<f32> {
    let c = rot(0.16) * (p - vec2<f32>(0.0, 0.56));
    let r = length(c);
    let hole = 0.150 + 0.004 * beat();
    // Light of the stars gets bent around
    let bent = c * (1.0 - 0.028 / max(r * r, 0.01));
    var col = vec3<f32>(0.01, 0.01, 0.04) + stars(bent * 0.9, t * 0.25);
    col += vec3<f32>(0.10, 0.08, 0.20) * fbm(bent * 4.0 + 3.0);
    if r < hole { col = vec3<f32>(0.0); }

    // The far side of the disk is seen above and below the hole
    let ring = abs(r - hole * 1.16);
    let swirl = fbm(vec2<f32>(atan2(c.y, c.x) * 3.0 + t * 0.6, r * 30.0));
    col += vec3<f32>(1.0, 0.66, 0.30) * (0.0045 / (ring + 0.005)) * (0.5 + 0.7 * swirl) * step(hole, r + 0.004);
    let flat = vec2<f32>(c.x, c.y * 9.0);
    let fr = length(flat);
    let disk = smoothstep(hole * 1.15, hole * 1.4, fr) * smoothstep(0.72, 0.20, fr);
    let dust = 0.35 + 0.9 * noise(vec2<f32>(fr * 38.0, atan2(flat.y, flat.x) * 2.0 - t * 1.2 / (fr + 0.2)));
    let front = select(smoothstep(hole, hole * 1.05, r), 1.0, c.y < 0.0);
    let doppler = 1.0 - 0.45 * clamp(c.x / 0.5, -1.0, 1.0);
    return col + mix(vec3<f32>(0.95, 0.35, 0.10), vec3<f32>(1.0, 0.90, 0.72), smoothstep(0.55, 0.16, fr)) * disk * dust * front * doppler * (0.9 + 0.35 * stage.pulse);
}

fn part_rain_city(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = mix(vec3<f32>(0.55, 0.22, 0.10), vec3<f32>(0.03, 0.04, 0.12), smoothstep(0.1, 0.95, p.y + 0.12 * fbm(p * 3.0 + t * 0.05)));
    for (var i = 1; i <= 3; i++) {
        let k = f32(i);
        let x = p.x * (9.0 - 1.8 * k) + stage.demo.x * 0.10 * k + k * 31.0;
        let house = floor(x);
        let h = (0.88 - 0.17 * k) * (0.45 + 0.55 * hash(vec2<f32>(house, k)));
        let inside = abs(fract(x) - 0.5) < 0.46;
        if inside && p.y < h {
            let body = mix(vec3<f32>(0.24, 0.12, 0.13), vec3<f32>(0.03, 0.03, 0.07), k / 3.0);
            let w = vec2<f32>(fract(x) * 9.0, p.y * 44.0);
            let lit = step(0.70, hash(floor(w) + house * 3.0 + k)) * step(0.25, fract(w.x)) * step(0.35, fract(w.y));
            let tint = select(vec3<f32>(1.0, 0.72, 0.32), vec3<f32>(0.35, 0.85, 1.0), hash(vec2<f32>(house, 8.0)) > 0.65);
            col = body + tint * lit * (0.20 + 0.18 * k);
            // Neon sign
            let sign_y = h * (0.55 + 0.25 * hash(vec2<f32>(house, 12.0)));
            if hash(vec2<f32>(house, k + 20.0)) > 0.66 && abs(fract(x) - 0.5) < 0.09 && abs(p.y - sign_y) < 0.07 {
                let on = 0.55 + 0.45 * beat() * step(0.4, hash(vec2<f32>(house, floor(stage.demo.x * 4.0))));
                col = rainbow(hash(vec2<f32>(house, 2.0))) * on * step(0.30, fract(p.y * 36.0));
            }
        } else {
            col = mix(col, vec3<f32>(0.40, 0.17, 0.12), 0.10);
        }
    }
    // Flying cars
    for (var i = 0; i < 4; i++) {
        let k = f32(i);
        let way = select(-1.0, 1.0, i % 2 == 0);
        let at = vec2<f32>((fract(t * (0.05 + 0.02 * k) + k * 0.37) * 3.2 - 1.6) * way, 0.50 + 0.11 * k + 0.01 * sin(t + k));
        let q = p - at;
        col += vec3<f32>(1.0, 0.95, 0.8) * 0.0009 / (dot(q, q) + 0.00012) * 0.20;
        let tail = q + vec2<f32>(0.035 * way, 0.0);
        col += vec3<f32>(1.0, 0.1, 0.1) * 0.0005 / (dot(tail, tail) + 0.0001) * 0.20;
    }
    let drop = vec2<f32>((p.x + p.y * 0.12) * 75.0, p.y * 4.0 + t * 5.0);
    let lane = floor(drop.x);
    col += vec3<f32>(0.6, 0.75, 1.0) * 0.28 * step(0.75, hash(vec2<f32>(lane, floor(drop.y + hash(vec2<f32>(lane, 1.0)) * 9.0)))) * smoothstep(0.35, 0.0, abs(fract(drop.x) - 0.5)) * fract(drop.y + hash(vec2<f32>(lane, 1.0)) * 9.0);
    return col;
}

fn sea_height(x: f32, k: f32, t: f32) -> f32 {
    return 0.020 * sin(x * 5.0 + t * 1.1 + k * 2.0) + 0.011 * sin(x * 11.0 - t * 1.6 + k);
}

fn part_sea(p: vec2<f32>, t: f32) -> vec3<f32> {
    var col = mix(vec3<f32>(0.14, 0.26, 0.40), vec3<f32>(0.02, 0.04, 0.14), smoothstep(0.35, 1.0, p.y));
    let moon = p - vec2<f32>(0.38, 0.77);
    let clouds = fbm(vec2<f32>(p.x * 2.0 - t * 0.05, p.y * 5.0));
    col += vec3<f32>(0.75, 0.85, 0.95) * 0.25 * smoothstep(0.5, 0.0, length(moon));
    col = mix(col, vec3<f32>(0.96, 0.96, 0.86) * (0.88 + 0.12 * noise(p * 24.0)), smoothstep(0.115, 0.110, length(moon)));
    col = mix(col, vec3<f32>(0.07, 0.11, 0.20) + vec3<f32>(0.25, 0.32, 0.4) * smoothstep(0.6, 0.1, length(moon)), smoothstep(0.42, 0.75, clouds) * 0.85 * smoothstep(0.35, 0.6, p.y));

    // The ship rocks on the waves
    let heave = sea_height(-0.25, 1.0, t);
    let q = rot(0.10 * sin(t * 1.1)) * (p - vec2<f32>(-0.28, 0.37 + heave)) * 1.25;
    let hull = max(abs(q.x) - 0.19 - q.y * 0.5, max(q.y - 0.045 - 0.9 * q.x * q.x, -0.06 - q.y));
    var ship = hull;
    for (var i = -1; i <= 1; i++) {
        let mast = q - vec2<f32>(f32(i) * 0.115, 0.0);
        let tall = 0.40 - 0.07 * f32(i * i);
        ship = min(ship, max(abs(mast.x) - 0.005, max(mast.y - tall, -mast.y)));
        let row = fract(mast.y / 0.125) - 0.5;
        let belly = abs(mast.x - 0.022 * cos(row * 3.0)) - 0.050 + 0.02 * mast.y / tall;
        if mast.y > 0.075 && mast.y < tall - 0.02 { ship = min(ship, max(belly, abs(row) * 0.125 - 0.050)); }
    }
    let flag = q - vec2<f32>(0.03, 0.42 + 0.006 * sin(q.x * 60.0 + t * 8.0));
    ship = min(ship, max(abs(flag.x) - 0.03, abs(flag.y) - 0.017));
    col = mix(col, vec3<f32>(0.03, 0.03, 0.06), smoothstep(0.003, 0.0, ship));
    if abs(q.y - 0.005) < 0.007 && abs(fract(q.x * 16.0) - 0.5) < 0.16 && abs(q.x) < 0.15 { col = vec3<f32>(1.0, 0.75, 0.3); }

    for (var i = 1; i <= 5; i++) {
        let k = f32(i);
        let x = p.x + stage.demo.x * 0.05 * k;
        let h = 0.38 - 0.065 * (k - 1.0) + sea_height(x, k, t) * (0.7 + 0.35 * k);
        if p.y < h {
            let foam = smoothstep(0.012, 0.0, h - p.y);
            let path = smoothstep(0.30, 0.0, abs(p.x - 0.38 + 0.03 * sin(p.y * 80.0 + t * 3.0))) * step(0.5, noise(vec2<f32>(p.x * 30.0, p.y * 90.0 - t * 2.0)));
            col = mix(vec3<f32>(0.08, 0.20, 0.32), vec3<f32>(0.02, 0.07, 0.15), k / 5.0) + vec3<f32>(0.45, 0.60, 0.70) * foam * 0.6 + vec3<f32>(0.9, 0.9, 0.75) * path * 0.35;
        }
    }
    return col;
}

fn part(id: i32, p: vec2<f32>, t: f32) -> vec3<f32> {
    switch id {
        case 0: { return part_plasma(p, t); }
        case 1: { return part_tunnel(p, t); }
        case 2: { return part_copper(p, t); }
        case 3: { return part_rotozoom(p, t); }
        case 4: { return part_metaballs(p, t); }
        case 5: { return part_cubes(p, t); }
        case 6: { return part_cave(p, t); }
        case 7: { return part_boing(p, t); }
        case 8: { return part_atari(p, t); }
        case 9: { return part_sunset_grid(p, t); }
        case 10: { return part_desert(p, t); }
        case 11: { return part_campfire(p, t); }
        case 12: { return part_vectors(p, t); }
        case 13: { return part_twister(p, t); }
        case 14: { return part_black_hole(p, t); }
        case 15: { return part_rain_city(p, t); }
        default: { return part_sea(p, t); }
    }
}

// The letters ride on a wave, 0 where there is none
fn scroller(p: vec2<f32>, t: f32) -> f32 {
    let size = 0.0125; // of a single dot
    let x = p.x / size + stage.scroll.y;
    let letter = floor(x / 6.0);
    let y = (p.y - 0.56 - 0.05 * sin(letter * 0.35 - t * 2.2)) / size;
    if x < 0.0 || letter >= stage.scroll.x || y < 0.0 || y >= 7.0 { return 0.0; }
    let column = u32(floor(x - letter * 6.0));
    if column > 4u { return 0.0; }
    let i = u32(letter);
    let code = (stage.text[i / 16u][(i / 4u) % 4u] >> ((i % 4u) * 8u)) & 255u;
    let glyph = code * 2u + column / 4u;
    let bits = (stage.font[glyph / 4u][glyph % 4u] >> ((column % 4u) * 8u)) & 255u;
    let row = 6u - u32(floor(y));
    return f32((bits >> row) & 1u) * (0.45 + 0.09 * y);
}

@fragment
fn fs_demo(in: VertexOutput) -> @location(0) vec4<f32> {
    let h = stage.horizon;
    let t = stage.time;
    var at = in.position.xy;
    let dot_size = stage.look.x * stage.scale;
    if dot_size > 0.0 { at = (floor(at / dot_size) + 0.5) * dot_size; }
    var p = vec2<f32>((at.x - stage.size.x * 0.5) / h, 1.0 - at.y / h);

    // Bad notes break the picture into stripes
    let trouble = max(stage.shake, stage.gloom * 0.35);
    let stripe = floor(p.y * 28.0);
    p.x += trouble * 0.16 * (hash(vec2<f32>(stripe, floor(t * 18.0))) - 0.5) * step(0.45, hash(vec2<f32>(stripe, floor(t * 9.0) + 4.0)));

    // Dissolves from one part to another in blocks
    let block = hash(floor(p * 14.0) + 40.0);
    let id = select(stage.demo.y, stage.demo.z, block < stage.demo.w);
    let zoom = 1.0 - 0.03 * stage.pulse;
    var col = part(i32(id), vec2<f32>(p.x * zoom, 0.5 + (p.y - 0.5) * zoom), t);
    col *= 1.0 + 0.8 * smoothstep(0.0, 0.5, stage.demo.w) * smoothstep(1.0, 0.5, stage.demo.w);

    // Always sharp, so that everyone can read it
    let text_at = vec2<f32>((in.position.x - stage.size.x * 0.5) / h, 1.0 - in.position.y / h);
    let letter = scroller(text_at, t);
    let shadow = scroller(text_at + vec2<f32>(-0.007, 0.007), t);
    // The notes in front have to stay readable
    col = clamp(col, vec3<f32>(0.0), vec3<f32>(1.3)) * (0.50 + 0.22 * stage.energy + 0.12 * stage.pulse + 0.08 * stage.fever);
    if shadow > 0.0 { col *= 0.25; }
    if letter > 0.0 { col = mix(rainbow(p.x * 0.35 + t * 0.12), vec3<f32>(1.0), 0.25) * letter; }

    let grey = vec3<f32>(dot(col, vec3<f32>(0.3, 0.5, 0.2)));
    col = mix(col, grey * vec3<f32>(1.0, 0.55, 0.55), stage.gloom * 0.7);
    return vec4<f32>(linear(col), 1.0);
}

// Lines and dark corners of an old monitor, over everything
@fragment
fn fs_crt(in: VertexOutput) -> @location(0) vec4<f32> {
    let line = 0.5 + 0.5 * cos(in.position.y / stage.scale * TAU / 3.0);
    let q = in.position.xy / stage.size * 2.0 - 1.0;
    let corner_shade = smoothstep(0.75, 1.55, length(q * vec2<f32>(0.95, 1.0)));
    return vec4<f32>(0.0, 0.0, 0.0, clamp(line * 0.20 + corner_shade * 0.55, 0.0, 0.8) * stage.look.y);
}
