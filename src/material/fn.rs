use super::*;

/// Deterministic 2D integer hash returning a value in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `i32` - Grid X index.
/// - `i32` - Grid Y index.
/// - `u32` - Deterministic seed.
///
/// # Returns
///
/// - `f32` - Hash value in `[0.0, 1.0]`.
fn hash2i(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut n: u32 = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0x00FF_FFFF) as f32 / 16_777_215.0
}

/// Clamped smoothstep interpolation curve.
///
/// # Arguments
///
/// - `f32` - Input parameter.
///
/// # Returns
///
/// - `f32` - Smoothed value in `[0.0, 1.0]`.
fn smoothstep(t: f32) -> f32 {
    let c: f32 = t.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

/// Scalar linear interpolation.
///
/// # Arguments
///
/// - `f32` - Start value.
/// - `f32` - End value.
/// - `f32` - Blend factor.
///
/// # Returns
///
/// - `f32` - Interpolated scalar.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// RGB vector linear interpolation.
///
/// # Arguments
///
/// - `[f32; 3]` - Start RGB color.
/// - `[f32; 3]` - End RGB color.
/// - `f32` - Blend factor.
///
/// # Returns
///
/// - `[f32; 3]` - Interpolated RGB color.
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}

/// Packs a normalized RGB triplet and byte alpha into RGBA8.
///
/// # Arguments
///
/// - `[f32; 3]` - Normalized RGB channels in `[0.0, 1.0]`.
/// - `u8` - Alpha channel byte.
///
/// # Returns
///
/// - `[u8; 4]` - Packed RGBA8 texel.
fn pack_rgba(rgb: [f32; 3], a: u8) -> [u8; 4] {
    [
        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
        a,
    ]
}

/// Packs metallic and roughness scalars into a glTF metallic-roughness RGBA8 texel.
///
/// # Arguments
///
/// - `f32` - Metallic factor in `[0.0, 1.0]`.
/// - `f32` - Roughness factor in `[0.03, 0.99]`.
///
/// # Returns
///
/// - `[u8; 4]` - Packed MR texel (`G = roughness`, `B = metallic`).
fn pack_mr(metallic: f32, roughness: f32) -> [u8; 4] {
    let g: u8 = (roughness.clamp(0.03, 0.99) * 255.0).round() as u8;
    let b: u8 = (metallic.clamp(0.0, 1.0) * 255.0).round() as u8;
    [0, g, b, 255]
}

/// Periodic seamless 2D value noise over `[0, 1)^2`.
///
/// # Arguments
///
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Tile frequency.
/// - `u32` - Seed.
///
/// # Returns
///
/// - `f32` - Noise sample in `[0.0, 1.0]`.
fn tile_value_noise(u: f32, v: f32, freq: u32, seed: u32) -> f32 {
    let f: i32 = freq.max(1) as i32;
    let fx: f32 = u * f as f32;
    let fy: f32 = v * f as f32;
    let x0: i32 = fx.floor() as i32;
    let y0: i32 = fy.floor() as i32;
    let tx: f32 = smoothstep(fx - x0 as f32);
    let ty: f32 = smoothstep(fy - y0 as f32);
    let ix0: i32 = x0.rem_euclid(f);
    let iy0: i32 = y0.rem_euclid(f);
    let ix1: i32 = (ix0 + 1) % f;
    let iy1: i32 = (iy0 + 1) % f;
    let v00: f32 = hash2i(ix0, iy0, seed);
    let v10: f32 = hash2i(ix1, iy0, seed);
    let v01: f32 = hash2i(ix0, iy1, seed);
    let v11: f32 = hash2i(ix1, iy1, seed);
    lerp(lerp(v00, v10, tx), lerp(v01, v11, tx), ty)
}

/// Seamless multi-octave fBm noise over `[0, 1)^2`.
///
/// # Arguments
///
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Base frequency.
/// - `u32` - Octave count.
/// - `u32` - Seed.
///
/// # Returns
///
/// - `f32` - Fractal noise value in `[0.0, 1.0]`.
fn tile_fbm(u: f32, v: f32, base_freq: u32, octaves: u32, seed: u32) -> f32 {
    let mut sum: f32 = 0.0;
    let mut amp: f32 = 0.5;
    let mut norm: f32 = 0.0;
    let mut freq: u32 = base_freq.max(1);
    for oct in 0..octaves {
        sum += tile_value_noise(u, v, freq, seed.wrapping_add(oct * 131)) * amp;
        norm += amp;
        amp *= 0.5;
        freq = freq.saturating_mul(2);
    }
    if norm > 0.0 { sum / norm } else { 0.5 }
}

/// Seamless toroidal Worley cellular distance `(f1, f2 - f1)`.
///
/// # Arguments
///
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Cell grid density.
/// - `u32` - Seed.
///
/// # Returns
///
/// - `(f32, f32)` - Nearest cell distance and edge bevel distance.
fn tile_worley(u: f32, v: f32, cells: u32, seed: u32) -> (f32, f32) {
    let c: i32 = cells.max(1) as i32;
    let fx: f32 = u * c as f32;
    let fy: f32 = v * c as f32;
    let cx: i32 = fx.floor() as i32;
    let cy: i32 = fy.floor() as i32;
    let mut f1: f32 = 10.0;
    let mut f2: f32 = 10.0;
    for dy in -1..=1_i32 {
        for dx in -1..=1_i32 {
            let nx: i32 = (cx + dx).rem_euclid(c);
            let ny: i32 = (cy + dy).rem_euclid(c);
            let px: f32 = (cx + dx) as f32 + hash2i(nx, ny, seed);
            let py: f32 = (cy + dy) as f32 + hash2i(nx, ny, seed.wrapping_add(7919));
            let d: f32 = (fx - px).hypot(fy - py);
            if d < f1 {
                f2 = f1;
                f1 = d;
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    (f1.min(1.5), (f2 - f1).clamp(0.0, 1.5))
}

/// Computes seamless Sobel tangent-space Normal map and micro-cavity AO map from a heightfield.
///
/// # Arguments
///
/// - `&[f32]` - Scalar heightfield of size `PBR_TEX_SIZE * PBR_TEX_SIZE`.
/// - `f32` - Normal-map slope strength.
///
/// # Returns
///
/// - `(Vec<u8>, Vec<u8>)` - Tangent normal RGBA8 buffer and cavity AO RGBA8 buffer.
pub(crate) fn build_maps_from_height(height: &[f32], strength: f32) -> (Vec<u8>, Vec<u8>) {
    let s: usize = PBR_TEX_SIZE;
    let mask: usize = s - 1;
    let mut normal: Vec<u8> = vec![0_u8; s * s * 4];
    let mut ao: Vec<u8> = vec![255_u8; s * s * 4];
    for y in 0..s {
        let ym: usize = (y + s - 1) & mask;
        let yp: usize = (y + 1) & mask;
        let ym2: usize = (y + s - 2) & mask;
        let yp2: usize = (y + 2) & mask;
        for x in 0..s {
            let xm: usize = (x + s - 1) & mask;
            let xp: usize = (x + 1) & mask;
            let xm2: usize = (x + s - 2) & mask;
            let xp2: usize = (x + 2) & mask;
            let tl: f32 = height[ym * s + xm];
            let tc: f32 = height[ym * s + x];
            let tr: f32 = height[ym * s + xp];
            let ml: f32 = height[y * s + xm];
            let mc: f32 = height[y * s + x];
            let mr: f32 = height[y * s + xp];
            let bl: f32 = height[yp * s + xm];
            let bc: f32 = height[yp * s + x];
            let br: f32 = height[yp * s + xp];
            let gx: f32 = (tr + 2.0 * mr + br) - (tl + 2.0 * ml + bl);
            let gy: f32 = (bl + 2.0 * bc + br) - (tl + 2.0 * tc + tr);
            let nx: f32 = -gx * strength;
            let ny: f32 = -gy * strength;
            let inv: f32 = 1.0 / (nx * nx + ny * ny + 1.0).sqrt();
            let off: usize = (y * s + x) * 4;
            normal[off] = ((nx * inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            normal[off + 1] = ((ny * inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            normal[off + 2] = ((inv * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8;
            normal[off + 3] = 255;
            let ring_avg: f32 = (height[ym2 * s + x]
                + height[yp2 * s + x]
                + height[y * s + xm2]
                + height[y * s + xp2]
                + tc
                + bc
                + ml
                + mr)
                * 0.125;
            let cavity: f32 = (ring_avg - mc).clamp(0.0, 0.45);
            let ao_u8: u8 = ((1.0 - cavity * 1.15).clamp(0.42, 1.0) * 255.0).round() as u8;
            ao[off] = ao_u8;
            ao[off + 1] = ao_u8;
            ao[off + 2] = ao_u8;
            ao[off + 3] = 255;
        }
    }
    (normal, ao)
}

/// Performs a 2x2 box-filter mipmap downsample on an RGBA8 image.
///
/// # Arguments
///
/// - `&[u8]` - Source RGBA8 pixel buffer.
/// - `usize` - Source width in pixels.
/// - `usize` - Source height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Half-resolution RGBA8 pixel buffer.
fn downsample_rgba8_box(src: &[u8], src_w: usize, src_h: usize) -> Vec<u8> {
    let dst_w: usize = (src_w / 2).max(1);
    let dst_h: usize = (src_h / 2).max(1);
    let mut dst: Vec<u8> = vec![0_u8; dst_w * dst_h * 4];
    for y in 0..dst_h {
        let sy0: usize = (y * 2).min(src_h - 1);
        let sy1: usize = (sy0 + 1).min(src_h - 1);
        for x in 0..dst_w {
            let sx0: usize = (x * 2).min(src_w - 1);
            let sx1: usize = (sx0 + 1).min(src_w - 1);
            let i00: usize = (sy0 * src_w + sx0) * 4;
            let i10: usize = (sy0 * src_w + sx1) * 4;
            let i01: usize = (sy1 * src_w + sx0) * 4;
            let i11: usize = (sy1 * src_w + sx1) * 4;
            let o: usize = (y * dst_w + x) * 4;
            for c in 0..4_usize {
                let sum: u32 = src[i00 + c] as u32
                    + src[i10 + c] as u32
                    + src[i01 + c] as u32
                    + src[i11 + c] as u32;
                dst[o + c] = ((sum + 2) >> 2) as u8;
            }
        }
    }
    dst
}

/// Generates a full mipmap upload chain for a single RGBA8 texture slot.
///
/// # Arguments
///
/// - `&mut Vec<GpuTextureMipUpload>` - Output mip upload list.
/// - `u32` - Target texture slot index.
/// - `bool` - Whether the texture uses sRGB encoding.
/// - `Vec<u8>` - Level-0 RGBA8 pixel data.
fn push_mip_chain(
    uploads: &mut Vec<GpuTextureMipUpload>,
    slot: u32,
    is_srgb: bool,
    mut data: Vec<u8>,
) {
    let mut levels: Vec<(u32, u32, Vec<u8>)> = Vec::with_capacity(10);
    let mut w: usize = PBR_TEX_SIZE;
    let mut h: usize = PBR_TEX_SIZE;
    loop {
        levels.push((w as u32, h as u32, data.clone()));
        if w == 1 && h == 1 {
            break;
        }
        data = downsample_rgba8_box(&data, w, h);
        w = (w / 2).max(1);
        h = (h / 2).max(1);
    }
    let total: u8 = levels.len() as u8;
    for (mip, (lw, lh, rgba8)) in levels.into_iter().enumerate() {
        let mut up: GpuTextureMipUpload = GpuTextureMipUpload::default();
        up.set_texture_slot(slot);
        up.set_mip_level(mip as u8);
        up.set_total_mip_levels(total);
        up.set_is_srgb(is_srgb);
        up.set_min_lod_clamp(0);
        up.set_width(lw);
        up.set_height(lh);
        up.set_rgba8(rgba8);
        uploads.push(up);
    }
}

/// Evaluates natural PBR texel channels `(rgb, alpha, metallic, roughness, height, emissive)` for `mat`.
///
/// # Arguments
///
/// - `MaterialId` - Target material identifier.
/// - `f32` - Horizontal UV coordinate in `[0, 1)`.
/// - `f32` - Vertical UV coordinate in `[0, 1)`.
/// - `f32` - Coarse fBm noise sample.
/// - `f32` - Fine fBm noise sample.
/// - `(f32, f32)` - Cellular Worley `(f1, edge)` distances.
/// - `u32` - Material deterministic seed.
///
/// # Returns
///
/// - `([f32; 3], u8, f32, f32, f32, [f32; 3])` - Packed material surface properties at `(u, v)`.
fn eval_material_texel(
    mat: MaterialId,
    u: f32,
    v: f32,
    f1: f32,
    f2: f32,
    worley: (f32, f32),
    seed: u32,
) -> ([f32; 3], u8, f32, f32, f32, [f32; 3]) {
    let (w1, we): (f32, f32) = worley;
    match mat {
        MaterialId::GrassTop => {
            let blade: f32 = tile_fbm(u * 2.0, v * 2.0, 16, 3, seed + 9);
            let col: [f32; 3] = lerp3(
                [0.24, 0.43, 0.16],
                [0.40, 0.59, 0.23],
                f1 * 0.58 + blade * 0.42,
            );
            (
                col,
                255,
                0.0,
                0.88 - blade * 0.06,
                0.42 + blade * 0.35,
                [0.0; 3],
            )
        }
        MaterialId::GrassSide => {
            let edge: f32 = 0.21 + f1 * 0.11;
            if v < edge {
                let col: [f32; 3] = lerp3([0.25, 0.44, 0.17], [0.39, 0.57, 0.22], f2);
                (col, 255, 0.0, 0.88, 0.62 + f2 * 0.22, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.31, 0.22, 0.15], [0.46, 0.34, 0.24], f1);
                (col, 255, 0.0, 0.92, 0.38 + f2 * 0.25, [0.0; 3])
            }
        }
        MaterialId::Dirt => {
            let col: [f32; 3] = lerp3(
                [0.30, 0.21, 0.14],
                [0.46, 0.34, 0.23],
                f1 * 0.68 + f2 * 0.32,
            );
            (col, 255, 0.0, 0.93, 0.36 + f1 * 0.38, [0.0; 3])
        }
        MaterialId::Sand => {
            let ripple: f32 = (v * TAU * 5.0 + f1 * 2.0).sin() * 0.5 + 0.5;
            let col: [f32; 3] = lerp3(
                [0.74, 0.67, 0.51],
                [0.86, 0.80, 0.65],
                ripple * 0.40 + f2 * 0.60,
            );
            (
                col,
                255,
                0.0,
                0.86,
                0.45 + ripple * 0.18 + f2 * 0.12,
                [0.0; 3],
            )
        }
        MaterialId::Snow => {
            let sparkle: f32 = smoothstep((f2 - 0.72) * 5.0);
            let col: [f32; 3] = lerp3(
                [0.86, 0.90, 0.95],
                [0.97, 0.98, 1.0],
                f1 * 0.7 + sparkle * 0.3,
            );
            (
                col,
                255,
                0.0,
                0.74 - sparkle * 0.18,
                0.52 + f1 * 0.14,
                [0.0; 3],
            )
        }
        MaterialId::Bedrock => {
            let col: [f32; 3] = lerp3([0.11, 0.11, 0.13], [0.26, 0.26, 0.28], f1);
            (col, 255, 0.0, 0.90, 0.25 + w1 * 0.55, [0.0; 3])
        }
        MaterialId::Stone => {
            let col: [f32; 3] = lerp3(
                [0.41, 0.42, 0.44],
                [0.56, 0.57, 0.59],
                f1 * 0.62 + f2 * 0.38,
            );
            (col, 255, 0.0, 0.84 - f2 * 0.08, 0.40 + f1 * 0.34, [0.0; 3])
        }
        MaterialId::Cobblestone => {
            let edge: f32 = smoothstep(we * 3.4);
            let col: [f32; 3] = lerp3(
                [0.24, 0.25, 0.26],
                [0.52, 0.53, 0.54],
                edge * (0.58 + f1 * 0.42),
            );
            (
                col,
                255,
                0.0,
                0.80 + (1.0 - edge) * 0.14,
                0.25 + edge * 0.58,
                [0.0; 3],
            )
        }
        MaterialId::Deepslate => {
            let tile_row: f32 = (v * 6.0).fract();
            let shift: f32 = if ((v * 6.0).floor() as i32) % 2 == 0 {
                0.0
            } else {
                0.5
            };
            let tile_col: f32 = (u * 8.0 + shift).fract();
            let ridge: f32 = smoothstep((tile_col - 0.5).abs() * 2.0);
            let lip: f32 = smoothstep(tile_row * 6.0);
            let col: [f32; 3] = lerp3([0.16, 0.18, 0.21], [0.28, 0.31, 0.35], lip * 0.6 + f2 * 0.4);
            (
                col,
                255,
                0.02,
                0.72 + f1 * 0.14,
                0.28 + lip * 0.46 + ridge * 0.14,
                [0.0; 3],
            )
        }
        MaterialId::GoldOre => {
            let vein: bool = w1 < 0.26 && f2 > 0.52;
            let col: [f32; 3] = if vein {
                [0.94, 0.76, 0.26]
            } else {
                lerp3([0.40, 0.41, 0.43], [0.54, 0.55, 0.57], f1)
            };
            (
                col,
                255,
                if vein { 0.88 } else { 0.0 },
                if vein { 0.26 } else { 0.84 },
                if vein { 0.72 } else { 0.45 + f1 * 0.20 },
                [0.0; 3],
            )
        }
        MaterialId::DiamondOre => {
            let gem: bool = w1 < 0.24 && f2 > 0.55;
            let col: [f32; 3] = if gem {
                [0.32, 0.86, 0.90]
            } else {
                lerp3([0.39, 0.40, 0.42], [0.52, 0.53, 0.55], f1)
            };
            (
                col,
                255,
                if gem { 0.20 } else { 0.0 },
                if gem { 0.14 } else { 0.84 },
                if gem { 0.76 } else { 0.45 + f1 * 0.20 },
                [0.0; 3],
            )
        }
        MaterialId::CoalOre => {
            let vein: bool = w1 < 0.29 && f2 > 0.46;
            let col: [f32; 3] = if vein {
                [0.12, 0.12, 0.14]
            } else {
                lerp3([0.40, 0.41, 0.43], [0.54, 0.55, 0.57], f1)
            };
            (
                col,
                255,
                0.0,
                if vein { 0.62 } else { 0.84 },
                if vein { 0.64 } else { 0.44 + f1 * 0.2 },
                [0.0; 3],
            )
        }
        MaterialId::IronOre => {
            let vein: bool = w1 < 0.27 && f2 > 0.50;
            let col: [f32; 3] = if vein {
                [0.78, 0.61, 0.48]
            } else {
                lerp3([0.40, 0.41, 0.43], [0.54, 0.55, 0.57], f1)
            };
            (
                col,
                255,
                if vein { 0.48 } else { 0.0 },
                if vein { 0.44 } else { 0.84 },
                if vein { 0.70 } else { 0.44 + f1 * 0.2 },
                [0.0; 3],
            )
        }
        MaterialId::RedstoneOre => {
            let vein: bool = w1 < 0.25 && f2 > 0.52;
            let col: [f32; 3] = if vein {
                [0.86, 0.16, 0.14]
            } else {
                lerp3([0.39, 0.40, 0.42], [0.52, 0.53, 0.55], f1)
            };
            let em: [f32; 3] = if vein { [0.85, 0.12, 0.10] } else { [0.0; 3] };
            (
                col,
                255,
                0.0,
                if vein { 0.34 } else { 0.84 },
                if vein { 0.72 } else { 0.44 + f1 * 0.2 },
                em,
            )
        }
        MaterialId::LapisOre => {
            let vein: bool = w1 < 0.27 && f2 > 0.50;
            let col: [f32; 3] = if vein {
                [0.16, 0.34, 0.80]
            } else {
                lerp3([0.40, 0.41, 0.43], [0.54, 0.55, 0.57], f1)
            };
            (
                col,
                255,
                0.0,
                if vein { 0.36 } else { 0.84 },
                if vein { 0.72 } else { 0.44 + f1 * 0.2 },
                [0.0; 3],
            )
        }
        MaterialId::Obsidian => {
            let col: [f32; 3] = lerp3([0.07, 0.05, 0.12], [0.18, 0.12, 0.26], f1 * 0.5 + we * 0.5);
            (col, 255, 0.06, 0.26 + f2 * 0.14, 0.35 + we * 0.45, [0.0; 3])
        }
        MaterialId::Amethyst => {
            let facet: f32 = smoothstep(we * 3.2);
            let col: [f32; 3] = lerp3(
                [0.42, 0.18, 0.70],
                [0.74, 0.48, 0.94],
                facet * 0.7 + f2 * 0.3,
            );
            (
                col,
                255,
                0.08,
                0.18 + (1.0 - facet) * 0.16,
                0.30 + facet * 0.55,
                [0.32 * facet, 0.14 * facet, 0.54 * facet],
            )
        }
        MaterialId::OakBark => {
            let groove: f32 = tile_fbm(u * 3.0, v * 0.7, 8, 4, seed + 17);
            let col: [f32; 3] = lerp3([0.34, 0.25, 0.17], [0.50, 0.38, 0.26], groove);
            (col, 255, 0.0, 0.86, 0.28 + groove * 0.54, [0.0; 3])
        }
        MaterialId::OakPlanks => {
            let seam: bool = (v * 4.0).fract() < 0.045;
            let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 23);
            let col: [f32; 3] = if seam {
                [0.25, 0.17, 0.10]
            } else {
                lerp3([0.48, 0.35, 0.21], [0.64, 0.49, 0.31], grain)
            };
            (
                col,
                255,
                0.0,
                0.76,
                if seam { 0.28 } else { 0.54 + grain * 0.18 },
                [0.0; 3],
            )
        }
        MaterialId::OakLeaves => {
            let leaf: f32 = smoothstep((0.76 - w1) * 2.6);
            let canopy: f32 = (leaf * 0.62 + f2 * 0.38).clamp(0.0, 1.0);
            let pore: bool = w1 > 0.74 && f2 < 0.30;
            let deep: [f32; 3] = lerp3([0.14, 0.30, 0.10], [0.28, 0.50, 0.17], canopy);
            let col: [f32; 3] = lerp3(deep, [0.44, 0.64, 0.23], f1 * leaf);
            (
                col,
                if pore { 0 } else { 255 },
                0.0,
                0.70 - leaf * 0.08,
                0.32 + canopy * 0.52,
                [0.0; 3],
            )
        }
        MaterialId::CherryBark => {
            let bark: f32 = tile_fbm(u * 2.5, v * 0.8, 8, 4, seed + 31);
            let col: [f32; 3] = lerp3([0.33, 0.21, 0.23], [0.47, 0.33, 0.35], bark);
            (col, 255, 0.0, 0.82, 0.32 + bark * 0.48, [0.0; 3])
        }
        MaterialId::CherryPlanks => {
            let seam: bool = (v * 4.0).fract() < 0.045;
            let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 37);
            let col: [f32; 3] = if seam {
                [0.46, 0.30, 0.31]
            } else {
                lerp3([0.78, 0.60, 0.62], [0.90, 0.76, 0.78], grain)
            };
            (
                col,
                255,
                0.0,
                0.72,
                if seam { 0.28 } else { 0.54 + grain * 0.16 },
                [0.0; 3],
            )
        }
        MaterialId::CherryLeaves => {
            let petal: f32 = smoothstep((0.78 - w1) * 2.6);
            let canopy: f32 = (petal * 0.64 + f2 * 0.36).clamp(0.0, 1.0);
            let pore: bool = w1 > 0.75 && f2 < 0.28;
            let deep: [f32; 3] = lerp3([0.56, 0.24, 0.36], [0.88, 0.52, 0.65], canopy);
            let col: [f32; 3] = lerp3(deep, [0.98, 0.84, 0.90], f1 * petal);
            (
                col,
                if pore { 0 } else { 255 },
                0.0,
                0.64 - petal * 0.08,
                0.32 + canopy * 0.52,
                [0.0; 3],
            )
        }
        MaterialId::BirchBark => {
            let mark: f32 = tile_fbm(u * 0.9, v * 5.0, 8, 3, seed + 41);
            let lenticel: bool = mark > 0.71 && f2 > 0.48;
            let col: [f32; 3] = if lenticel {
                [0.20, 0.20, 0.21]
            } else {
                lerp3([0.76, 0.74, 0.70], [0.90, 0.88, 0.84], f1)
            };
            (
                col,
                255,
                0.0,
                0.80,
                if lenticel { 0.34 } else { 0.58 + f1 * 0.14 },
                [0.0; 3],
            )
        }
        MaterialId::BirchPlanks => {
            let seam: bool = (v * 4.0).fract() < 0.045;
            let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 43);
            let col: [f32; 3] = if seam {
                [0.52, 0.45, 0.33]
            } else {
                lerp3([0.72, 0.65, 0.48], [0.84, 0.78, 0.61], grain)
            };
            (
                col,
                255,
                0.0,
                0.72,
                if seam { 0.28 } else { 0.55 + grain * 0.15 },
                [0.0; 3],
            )
        }
        MaterialId::BirchLeaves => {
            let leaf: f32 = smoothstep((0.76 - w1) * 2.6);
            let canopy: f32 = (leaf * 0.60 + f2 * 0.40).clamp(0.0, 1.0);
            let pore: bool = w1 > 0.73 && f2 < 0.32;
            let col: [f32; 3] = lerp3([0.24, 0.42, 0.14], [0.50, 0.68, 0.24], canopy);
            (
                col,
                if pore { 0 } else { 255 },
                0.0,
                0.68,
                0.34 + canopy * 0.50,
                [0.0; 3],
            )
        }
        MaterialId::SpruceBark => {
            let groove: f32 = tile_fbm(u * 3.4, v * 0.6, 8, 4, seed + 47);
            let col: [f32; 3] = lerp3([0.14, 0.09, 0.06], [0.27, 0.18, 0.11], groove);
            (col, 255, 0.0, 0.90, 0.24 + groove * 0.60, [0.0; 3])
        }
        MaterialId::SprucePlanks => {
            let seam: bool = (v * 4.0).fract() < 0.045;
            let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 53);
            let col: [f32; 3] = if seam {
                [0.18, 0.11, 0.07]
            } else {
                lerp3([0.34, 0.23, 0.14], [0.46, 0.32, 0.20], grain)
            };
            (
                col,
                255,
                0.0,
                0.76,
                if seam { 0.28 } else { 0.55 + grain * 0.16 },
                [0.0; 3],
            )
        }
        MaterialId::SpruceLeaves => {
            let needle: f32 = smoothstep((0.78 - w1) * 2.8);
            let canopy: f32 = (needle * 0.62 + f2 * 0.38).clamp(0.0, 1.0);
            let pore: bool = w1 > 0.77 && f2 < 0.24;
            let col: [f32; 3] = lerp3([0.10, 0.24, 0.16], [0.24, 0.42, 0.29], canopy);
            (
                col,
                if pore { 0 } else { 255 },
                0.0,
                0.74,
                0.30 + canopy * 0.52,
                [0.0; 3],
            )
        }
        MaterialId::Gravel => {
            let pebble: f32 = smoothstep(we * 3.6);
            let col: [f32; 3] = lerp3(
                [0.34, 0.33, 0.33],
                [0.60, 0.58, 0.56],
                pebble * 0.65 + f2 * 0.35,
            );
            (col, 255, 0.0, 0.92, 0.26 + pebble * 0.55, [0.0; 3])
        }
        MaterialId::Sandstone => {
            let band: f32 = (v * 6.0 + f1 * 0.4).fract();
            let seam: bool = band < 0.08;
            let col: [f32; 3] = if seam {
                [0.64, 0.56, 0.40]
            } else {
                lerp3([0.76, 0.68, 0.50], [0.88, 0.82, 0.66], f1 * 0.6 + f2 * 0.4)
            };
            (
                col,
                255,
                0.0,
                0.84,
                if seam { 0.36 } else { 0.58 + f2 * 0.14 },
                [0.0; 3],
            )
        }
        MaterialId::Clay => {
            let col: [f32; 3] = lerp3([0.52, 0.55, 0.60], [0.65, 0.68, 0.72], f1 * 0.7 + f2 * 0.3);
            (col, 255, 0.0, 0.80, 0.46 + f1 * 0.18, [0.0; 3])
        }
        MaterialId::Brick => {
            let row_i: i32 = (v * 6.0).floor() as i32;
            let shift: f32 = if row_i % 2 == 0 { 0.0 } else { 0.5 };
            let bx: f32 = (u * 3.0 + shift).fract();
            let by: f32 = (v * 6.0).fract();
            let mortar: bool = bx < 0.05 || by < 0.08;
            let col: [f32; 3] = if mortar {
                [0.72, 0.70, 0.66]
            } else {
                lerp3([0.50, 0.23, 0.17], [0.66, 0.33, 0.24], f1)
            };
            (
                col,
                255,
                0.0,
                if mortar { 0.92 } else { 0.78 },
                if mortar { 0.30 } else { 0.62 + f2 * 0.14 },
                [0.0; 3],
            )
        }
        MaterialId::TuffBricks => {
            let row_i: i32 = (v * 4.0).floor() as i32;
            let shift: f32 = if row_i % 2 == 0 { 0.0 } else { 0.5 };
            let bx: f32 = (u * 2.0 + shift).fract();
            let by: f32 = (v * 4.0).fract();
            let mortar: bool = bx < 0.038 || by < 0.055;
            let col: [f32; 3] = if mortar {
                [0.36, 0.38, 0.40]
            } else {
                lerp3([0.52, 0.54, 0.56], [0.66, 0.68, 0.70], f1 * 0.7 + f2 * 0.3)
            };
            (
                col,
                255,
                0.0,
                if mortar { 0.90 } else { 0.76 },
                if mortar { 0.28 } else { 0.62 + f2 * 0.14 },
                [0.0; 3],
            )
        }
        MaterialId::Copper => {
            let border: bool = (u - 0.5).abs() > 0.44 || (v - 0.5).abs() > 0.44;
            let patina: f32 = smoothstep((f1 - 0.62) * 3.5);
            let base: [f32; 3] = lerp3([0.74, 0.44, 0.28], [0.34, 0.64, 0.54], patina * 0.45);
            let col: [f32; 3] = if border {
                lerp3(base, [0.44, 0.24, 0.16], 0.38)
            } else {
                base
            };
            (
                col,
                255,
                0.84 - patina * 0.3,
                0.30 + patina * 0.35,
                if border { 0.40 } else { 0.60 + f2 * 0.1 },
                [0.0; 3],
            )
        }
        MaterialId::Lantern => {
            let edge: bool = (u - 0.5).abs() > 0.38 || (v - 0.5).abs() > 0.38;
            let frame: bool = edge || (u - 0.5).abs() < 0.035;
            if frame {
                ([0.18, 0.17, 0.16], 255, 0.68, 0.48, 0.70, [0.0; 3])
            } else {
                let glow: f32 = 0.86 + f2 * 0.14;
                (
                    [1.0, 0.88, 0.58],
                    255,
                    0.0,
                    0.24,
                    0.40,
                    [glow, glow * 0.74, glow * 0.30],
                )
            }
        }
        MaterialId::Torch => {
            let in_stick: bool = (u - 0.5).abs() < 0.12 && v > 0.28;
            let in_flame: bool = (u - 0.5).abs() < 0.16 && (0.06..=0.34).contains(&v);
            if in_flame {
                let core: f32 =
                    (1.0 - ((u - 0.5).abs() * 6.0 + (v - 0.20).abs() * 4.0)).clamp(0.0, 1.0);
                let col: [f32; 3] = lerp3([1.0, 0.52, 0.10], [1.0, 0.96, 0.74], core);
                (col, 255, 0.0, 0.20, 0.70, [1.0, 0.78, 0.32])
            } else if in_stick {
                let col: [f32; 3] = lerp3([0.36, 0.24, 0.13], [0.50, 0.36, 0.20], f1);
                (col, 255, 0.0, 0.82, 0.55, [0.0; 3])
            } else {
                ([0.0; 3], 0, 0.0, 0.9, 0.0, [0.0; 3])
            }
        }
        MaterialId::Glowstone => {
            let crystal: f32 = smoothstep(we * 3.0);
            let col: [f32; 3] = lerp3([0.78, 0.56, 0.24], [1.0, 0.92, 0.66], crystal);
            (
                col,
                255,
                0.0,
                0.40,
                0.34 + crystal * 0.50,
                [crystal, crystal * 0.84, crystal * 0.44],
            )
        }
        MaterialId::Lava => {
            let crust: f32 = smoothstep((f1 - 0.56) * 3.2);
            let col: [f32; 3] = lerp3([1.0, 0.44, 0.08], [0.24, 0.07, 0.05], crust);
            let em: [f32; 3] = lerp3([1.0, 0.40, 0.06], [0.12, 0.02, 0.0], crust);
            (col, 255, 0.0, 0.48 + crust * 0.40, 0.38 + crust * 0.44, em)
        }
        MaterialId::Water => {
            let ripple: f32 = f1 * 0.58 + f2 * 0.42;
            let col: [f32; 3] = lerp3([0.11, 0.38, 0.52], [0.16, 0.47, 0.61], ripple);
            (col, 166, 0.0, 0.028, 0.48 + ripple * 0.04, [0.0; 3])
        }
        MaterialId::Glass => {
            let frame: bool = (u - 0.5).abs() > 0.455 || (v - 0.5).abs() > 0.455;
            if frame {
                ([0.34, 0.40, 0.46], 232, 0.36, 0.32, 0.70, [0.0; 3])
            } else {
                let sheen: f32 = smoothstep(1.0 - (u - v).abs() * 2.4) * 0.12;
                (
                    [0.74 + sheen, 0.88 + sheen * 0.5, 0.96],
                    94,
                    0.02,
                    0.05,
                    0.5,
                    [0.0; 3],
                )
            }
        }
        MaterialId::Ice => {
            let frost: f32 = f1 * 0.6 + we * 0.4;
            let col: [f32; 3] = lerp3([0.66, 0.84, 0.95], [0.88, 0.95, 0.99], frost);
            (
                col,
                192,
                0.0,
                0.18 + frost * 0.12,
                0.44 + frost * 0.20,
                [0.0; 3],
            )
        }
        MaterialId::Tnt => {
            let band: bool = v > 0.35 && v < 0.65;
            let col: [f32; 3] = if band {
                [0.90, 0.88, 0.84]
            } else {
                lerp3([0.70, 0.16, 0.14], [0.82, 0.22, 0.18], f2)
            };
            (col, 255, 0.0, 0.78, 0.48 + f2 * 0.12, [0.0; 3])
        }
        MaterialId::CraftingTop => {
            let border: bool = (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.42;
            let grid_u: f32 = ((u - 0.08) / 0.84 * 3.0).fract();
            let grid_v: f32 = ((v - 0.08) / 0.84 * 3.0).fract();
            let line: bool = !border && (grid_u < 0.06 || grid_v < 0.06);
            let col: [f32; 3] = if border {
                [0.34, 0.22, 0.12]
            } else if line {
                [0.20, 0.13, 0.08]
            } else {
                lerp3([0.56, 0.40, 0.23], [0.68, 0.51, 0.31], f1)
            };
            (
                col,
                255,
                0.0,
                0.74,
                if line { 0.32 } else { 0.58 },
                [0.0; 3],
            )
        }
        MaterialId::CraftingSide => {
            let top_band: bool = v < 0.22;
            let tool_stripe: bool = (u - 0.32).abs() < 0.06 && v > 0.34 && v < 0.80;
            let col: [f32; 3] = if top_band {
                [0.34, 0.22, 0.12]
            } else if tool_stripe {
                [0.58, 0.62, 0.66]
            } else {
                lerp3([0.48, 0.34, 0.19], [0.62, 0.46, 0.28], f1)
            };
            (
                col,
                255,
                if tool_stripe { 0.72 } else { 0.0 },
                if tool_stripe { 0.35 } else { 0.78 },
                0.55,
                [0.0; 3],
            )
        }
        MaterialId::FurnaceFront | MaterialId::FurnaceLitFront => {
            let lit: bool = matches!(mat, MaterialId::FurnaceLitFront);
            let upper_slot: bool = u > 0.22 && u < 0.78 && v > 0.18 && v < 0.40;
            let hearth: bool = u > 0.20 && u < 0.80 && v > 0.56 && v < 0.86;
            if hearth {
                if lit {
                    let glow: f32 = 0.75 + f2 * 0.25;
                    (
                        [1.0, 0.54, 0.14],
                        255,
                        0.0,
                        0.32,
                        0.22,
                        [glow, glow * 0.52, glow * 0.14],
                    )
                } else {
                    ([0.10, 0.10, 0.12], 255, 0.0, 0.92, 0.18, [0.0; 3])
                }
            } else if upper_slot {
                ([0.14, 0.14, 0.16], 255, 0.0, 0.90, 0.24, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.38, 0.39, 0.41], [0.54, 0.55, 0.57], f1);
                (col, 255, 0.0, 0.84, 0.56 + f2 * 0.12, [0.0; 3])
            }
        }
        MaterialId::FurnaceSide => {
            let border: bool = (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.42;
            let col: [f32; 3] = if border {
                [0.34, 0.35, 0.37]
            } else {
                lerp3([0.44, 0.45, 0.47], [0.58, 0.59, 0.61], f1)
            };
            (
                col,
                255,
                0.0,
                0.84,
                if border { 0.42 } else { 0.58 },
                [0.0; 3],
            )
        }
        MaterialId::ChestFront => {
            let rim: bool = (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.42;
            let border: bool = rim || (v - 0.34).abs() < 0.03;
            let clasp: bool = (u - 0.5).abs() < 0.08 && v > 0.26 && v < 0.48;
            if clasp {
                ([0.78, 0.78, 0.82], 255, 0.82, 0.30, 0.78, [0.0; 3])
            } else if border {
                ([0.24, 0.15, 0.08], 255, 0.0, 0.80, 0.42, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.52, 0.35, 0.16], [0.66, 0.46, 0.22], f1);
                (col, 255, 0.0, 0.72, 0.58 + f2 * 0.10, [0.0; 3])
            }
        }
        MaterialId::ChestSide => {
            let rim: bool = (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.42;
            let border: bool = rim || (v - 0.34).abs() < 0.03;
            let col: [f32; 3] = if border {
                [0.24, 0.15, 0.08]
            } else {
                lerp3([0.52, 0.35, 0.16], [0.66, 0.46, 0.22], f1)
            };
            (
                col,
                255,
                0.0,
                0.74,
                if border { 0.42 } else { 0.58 },
                [0.0; 3],
            )
        }
        MaterialId::BedTop => {
            let pillow: bool = v < 0.28 && u > 0.10 && u < 0.90;
            let col: [f32; 3] = if pillow {
                lerp3([0.86, 0.86, 0.84], [0.96, 0.96, 0.94], f1)
            } else {
                lerp3([0.66, 0.16, 0.16], [0.80, 0.22, 0.20], f1 * 0.7 + f2 * 0.3)
            };
            (
                col,
                255,
                0.0,
                0.88,
                if pillow { 0.66 } else { 0.54 },
                [0.0; 3],
            )
        }
        MaterialId::BedSide => {
            let blanket: bool = v < 0.52;
            let col: [f32; 3] = if blanket {
                lerp3([0.64, 0.16, 0.16], [0.76, 0.20, 0.19], f1)
            } else {
                lerp3([0.46, 0.32, 0.18], [0.58, 0.42, 0.25], f1)
            };
            (col, 255, 0.0, 0.82, 0.52, [0.0; 3])
        }
        MaterialId::TallGrass => {
            let stalk: f32 = ((u * 5.0).fract() - 0.5).abs();
            let height_ok: bool = v > 0.18 + (u * PI).sin().abs() * 0.22;
            let vis: bool = height_ok && stalk < 0.20;
            let col: [f32; 3] = lerp3([0.22, 0.44, 0.14], [0.42, 0.64, 0.22], 1.0 - v);
            (col, if vis { 255 } else { 0 }, 0.0, 0.78, 0.5, [0.0; 3])
        }
        MaterialId::Poppy => {
            let stem: bool = (u - 0.5).abs() < 0.05 && v > 0.42;
            let bloom: bool = (u - 0.5).hypot(v - 0.34) < 0.18;
            if bloom {
                ([0.84, 0.16, 0.14], 255, 0.0, 0.70, 0.6, [0.0; 3])
            } else if stem {
                ([0.22, 0.46, 0.15], 255, 0.0, 0.78, 0.5, [0.0; 3])
            } else {
                ([0.0; 3], 0, 0.0, 0.9, 0.0, [0.0; 3])
            }
        }
        MaterialId::Dandelion => {
            let stem: bool = (u - 0.5).abs() < 0.05 && v > 0.46;
            let bloom: bool = (u - 0.5).hypot(v - 0.38) < 0.16;
            if bloom {
                ([0.96, 0.84, 0.18], 255, 0.0, 0.68, 0.6, [0.0; 3])
            } else if stem {
                ([0.24, 0.48, 0.16], 255, 0.0, 0.78, 0.5, [0.0; 3])
            } else {
                ([0.0; 3], 0, 0.0, 0.9, 0.0, [0.0; 3])
            }
        }
        MaterialId::NetherPortal => {
            let dx: f32 = u - 0.5;
            let dy: f32 = v - 0.5;
            let rad: f32 = dx.hypot(dy);
            let ang: f32 = dy.atan2(dx);
            let swirl: f32 = (rad * 22.0 - ang * 3.0 + f1 * 5.0).sin() * 0.5 + 0.5;
            let rib: f32 = smoothstep((swirl * 0.72 + f2 * 0.28 - 0.30) * 1.6);
            let col: [f32; 3] = lerp3([0.30, 0.05, 0.56], [0.88, 0.40, 1.0], rib);
            let em: [f32; 3] = [0.42 + rib * 0.58, 0.08 + rib * 0.34, 0.72 + rib * 0.28];
            (col, 196, 0.0, 0.14, 0.44 + rib * 0.24, em)
        }
        MaterialId::Netherrack => {
            let crack: f32 = smoothstep(we * 4.2);
            let flesh: [f32; 3] = lerp3(
                [0.38, 0.11, 0.11],
                [0.58, 0.20, 0.16],
                f1 * 0.65 + f2 * 0.35,
            );
            let col: [f32; 3] = lerp3([0.16, 0.04, 0.05], flesh, crack);
            (
                col,
                255,
                0.0,
                0.90,
                0.22 + crack * 0.58 + f2 * 0.10,
                [0.0; 3],
            )
        }
        MaterialId::SoulSand => {
            let pit: f32 = smoothstep((w1 - 0.16) * 2.8);
            let col: [f32; 3] = lerp3(
                [0.14, 0.10, 0.08],
                [0.31, 0.24, 0.18],
                pit * 0.72 + f1 * 0.28,
            );
            (col, 255, 0.0, 0.94, 0.18 + pit * 0.56 + f2 * 0.10, [0.0; 3])
        }
        MaterialId::SoulSoil => {
            let wave: f32 = tile_fbm(u * 1.5, v * 2.5, 10, 4, seed + 19);
            let col: [f32; 3] = lerp3(
                [0.17, 0.13, 0.11],
                [0.33, 0.27, 0.22],
                wave * 0.68 + f2 * 0.32,
            );
            (col, 255, 0.0, 0.92, 0.30 + wave * 0.40, [0.0; 3])
        }
        MaterialId::Basalt => {
            let flute: f32 = (u * TAU * 4.0 + f1 * 0.55).sin() * 0.5 + 0.5;
            let seam: bool = (u * 4.0).fract() < 0.06;
            let grain: f32 = tile_fbm(u * 2.0, v * 0.8, 10, 3, seed + 29);
            let col: [f32; 3] = if seam {
                [0.11, 0.12, 0.15]
            } else {
                lerp3(
                    [0.19, 0.20, 0.24],
                    [0.38, 0.39, 0.43],
                    flute * 0.62 + grain * 0.38,
                )
            };
            (
                col,
                255,
                0.04,
                0.78,
                if seam { 0.22 } else { 0.42 + flute * 0.42 },
                [0.0; 3],
            )
        }
        MaterialId::Blackstone => {
            let edge: f32 = smoothstep(we * 3.8);
            let speck: bool = f2 > 0.78 && w1 < 0.35;
            let base: [f32; 3] = lerp3(
                [0.08, 0.08, 0.11],
                [0.22, 0.21, 0.26],
                edge * 0.7 + f1 * 0.3,
            );
            let col: [f32; 3] = if speck { [0.34, 0.30, 0.36] } else { base };
            (col, 255, 0.08, 0.68, 0.26 + edge * 0.54, [0.0; 3])
        }
        MaterialId::NetherBricks => {
            let row_i: i32 = (v * 4.0).floor() as i32;
            let shift: f32 = if row_i % 2 == 0 { 0.0 } else { 0.5 };
            let bx: f32 = (u * 2.0 + shift).fract();
            let by: f32 = (v * 4.0).fract();
            let mortar: bool = bx < 0.055 || by < 0.08;
            let col: [f32; 3] = if mortar {
                [0.08, 0.03, 0.04]
            } else {
                lerp3(
                    [0.22, 0.07, 0.09],
                    [0.38, 0.13, 0.15],
                    f1 * 0.72 + f2 * 0.28,
                )
            };
            (
                col,
                255,
                0.04,
                if mortar { 0.92 } else { 0.76 },
                if mortar { 0.24 } else { 0.64 + f2 * 0.12 },
                [0.0; 3],
            )
        }
        MaterialId::MagmaBlock => {
            let fissure: f32 = 1.0 - smoothstep(we * 4.6);
            let heat: f32 = (fissure * 0.80 + (1.0 - f1) * 0.25 * fissure).clamp(0.0, 1.0);
            let crust: [f32; 3] = lerp3([0.12, 0.06, 0.06], [0.26, 0.12, 0.09], f1);
            let molten: [f32; 3] = lerp3([1.0, 0.36, 0.04], [1.0, 0.90, 0.30], heat);
            let col: [f32; 3] = lerp3(crust, molten, heat);
            let em: [f32; 3] = [heat, heat * 0.48, heat * 0.08];
            (
                col,
                255,
                0.0,
                0.86 - heat * 0.52,
                0.68 - heat * 0.42 + f2 * 0.08,
                em,
            )
        }
        MaterialId::NetherQuartzOre => {
            let vein: bool = w1 < 0.27 && f2 > 0.47;
            let col: [f32; 3] = if vein {
                lerp3([0.84, 0.80, 0.76], [0.98, 0.96, 0.93], f1)
            } else {
                lerp3([0.34, 0.10, 0.10], [0.52, 0.18, 0.15], f1)
            };
            (
                col,
                255,
                0.04,
                if vein { 0.26 } else { 0.90 },
                if vein { 0.76 } else { 0.42 + we * 0.25 },
                [0.0; 3],
            )
        }
        MaterialId::NetherGoldOre => {
            let vein: bool = w1 < 0.26 && f2 > 0.49;
            let col: [f32; 3] = if vein {
                [0.98, 0.80, 0.22]
            } else {
                lerp3([0.34, 0.10, 0.10], [0.52, 0.18, 0.15], f1)
            };
            (
                col,
                255,
                if vein { 0.92 } else { 0.0 },
                if vein { 0.22 } else { 0.90 },
                if vein { 0.74 } else { 0.42 + we * 0.25 },
                [0.0; 3],
            )
        }
        MaterialId::AncientDebris => {
            let ring_d: f32 = (u - 0.5).hypot(v - 0.5);
            let spiral: f32 = (ring_d * 18.0 + f1 * 1.4).sin() * 0.5 + 0.5;
            let band: bool = spiral > 0.56 || (v * 5.0).fract() < 0.14;
            let col: [f32; 3] = if band {
                lerp3([0.46, 0.30, 0.20], [0.66, 0.46, 0.32], f2)
            } else {
                lerp3([0.16, 0.11, 0.10], [0.28, 0.20, 0.18], f1)
            };
            (
                col,
                255,
                if band { 0.78 } else { 0.28 },
                if band { 0.34 } else { 0.66 },
                if band { 0.72 } else { 0.36 + f2 * 0.16 },
                [0.0; 3],
            )
        }
        MaterialId::CrimsonNylium => {
            let tuft: f32 = tile_fbm(u * 2.0, v * 2.0, 14, 3, seed + 61);
            let spore: bool = f2 > 0.78 && w1 < 0.34;
            let turf: [f32; 3] = lerp3(
                [0.46, 0.07, 0.12],
                [0.80, 0.16, 0.20],
                tuft * 0.65 + f1 * 0.35,
            );
            let col: [f32; 3] = if spore { [0.96, 0.56, 0.48] } else { turf };
            (col, 255, 0.0, 0.84, 0.36 + tuft * 0.42, [0.0; 3])
        }
        MaterialId::CrimsonStem => {
            let ridge: f32 = tile_fbm(u * 3.6, v * 0.65, 8, 4, seed + 67);
            let sinew: f32 = smoothstep((ridge - 0.55) * 3.2);
            let col: [f32; 3] = lerp3(
                [0.24, 0.06, 0.13],
                [0.68, 0.16, 0.30],
                sinew * 0.7 + f2 * 0.3,
            );
            (col, 255, 0.0, 0.78, 0.24 + ridge * 0.60, [0.0; 3])
        }
        MaterialId::NetherWartBlock => {
            let dome: f32 = smoothstep((0.76 - w1) * 2.2);
            let col: [f32; 3] = lerp3(
                [0.36, 0.03, 0.07],
                [0.74, 0.11, 0.15],
                dome * 0.74 + f2 * 0.26,
            );
            (col, 255, 0.0, 0.76, 0.22 + dome * 0.64, [0.0; 3])
        }
        MaterialId::WarpedNylium => {
            let tuft: f32 = tile_fbm(u * 2.0, v * 2.0, 14, 3, seed + 71);
            let spore: bool = f2 > 0.76 && w1 < 0.34;
            let turf: [f32; 3] = lerp3(
                [0.07, 0.38, 0.42],
                [0.18, 0.80, 0.72],
                tuft * 0.65 + f1 * 0.35,
            );
            let col: [f32; 3] = if spore { [0.54, 0.98, 0.90] } else { turf };
            (col, 255, 0.0, 0.82, 0.36 + tuft * 0.42, [0.0; 3])
        }
        MaterialId::WarpedStem => {
            let ridge: f32 = tile_fbm(u * 3.6, v * 0.65, 8, 4, seed + 73);
            let vein: f32 = smoothstep((ridge - 0.52) * 3.0);
            let col: [f32; 3] = lerp3(
                [0.06, 0.20, 0.26],
                [0.18, 0.72, 0.68],
                vein * 0.72 + f2 * 0.28,
            );
            (col, 255, 0.0, 0.76, 0.24 + ridge * 0.60, [0.0; 3])
        }
        MaterialId::WarpedWartBlock => {
            let dome: f32 = smoothstep((0.76 - w1) * 2.2);
            let col: [f32; 3] = lerp3(
                [0.04, 0.30, 0.38],
                [0.16, 0.74, 0.70],
                dome * 0.74 + f2 * 0.26,
            );
            (col, 255, 0.0, 0.74, 0.22 + dome * 0.64, [0.0; 3])
        }
        MaterialId::SoulTorch => {
            let in_stick: bool = (u - 0.5).abs() < 0.12 && v > 0.28;
            let in_flame: bool = (u - 0.5).abs() < 0.17 && (0.05..=0.35).contains(&v);
            if in_flame {
                let core: f32 =
                    (1.0 - ((u - 0.5).abs() * 5.8 + (v - 0.20).abs() * 4.0)).clamp(0.0, 1.0);
                let col: [f32; 3] = lerp3([0.12, 0.78, 0.96], [0.86, 1.0, 1.0], core);
                (col, 255, 0.0, 0.18, 0.72, [0.22 + core * 0.78, 0.90, 1.0])
            } else if in_stick {
                let col: [f32; 3] = lerp3([0.22, 0.16, 0.12], [0.34, 0.26, 0.20], f1);
                (col, 255, 0.0, 0.84, 0.55, [0.0; 3])
            } else {
                ([0.0; 3], 0, 0.0, 0.9, 0.0, [0.0; 3])
            }
        }
        MaterialId::HeavenPortal => {
            let ripple: f32 = ((u * 4.0 + v * 3.0 + f1 * 2.2) * TAU).sin() * 0.5 + 0.5;
            let gold_ribbon: f32 = smoothstep((ripple * 0.65 + f2 * 0.35 - 0.52) * 2.8);
            let col: [f32; 3] = lerp3([0.26, 0.84, 0.98], [1.0, 0.90, 0.52], gold_ribbon);
            let em: [f32; 3] = lerp3([0.36, 0.90, 1.0], [1.0, 0.92, 0.56], gold_ribbon);
            (col, 190, 0.0, 0.10, 0.48 + ripple * 0.16, em)
        }
        MaterialId::AetherGrassTop => {
            let blade: f32 = tile_fbm(u * 2.0, v * 2.0, 16, 3, seed + 79);
            let col: [f32; 3] = lerp3(
                [0.24, 0.72, 0.66],
                [0.52, 0.94, 0.84],
                f1 * 0.55 + blade * 0.45,
            );
            (
                col,
                255,
                0.0,
                0.78 - blade * 0.06,
                0.44 + blade * 0.34,
                [0.0; 3],
            )
        }
        MaterialId::AetherGrassSide => {
            let edge: f32 = 0.22 + f1 * 0.10;
            if v < edge {
                let col: [f32; 3] = lerp3([0.26, 0.74, 0.68], [0.50, 0.92, 0.84], f2);
                (col, 255, 0.0, 0.80, 0.64 + f2 * 0.20, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.44, 0.48, 0.56], [0.60, 0.65, 0.74], f1);
                (col, 255, 0.0, 0.88, 0.38 + f2 * 0.24, [0.0; 3])
            }
        }
        MaterialId::AetherDirt => {
            let col: [f32; 3] = lerp3(
                [0.43, 0.47, 0.55],
                [0.61, 0.66, 0.74],
                f1 * 0.66 + f2 * 0.34,
            );
            (col, 255, 0.0, 0.88, 0.38 + f1 * 0.32, [0.0; 3])
        }
        MaterialId::Holystone => {
            let pearl: f32 = smoothstep((f2 - 0.66) * 4.0);
            let base: [f32; 3] = lerp3(
                [0.70, 0.73, 0.78],
                [0.88, 0.90, 0.94],
                f1 * 0.68 + we * 0.32,
            );
            let col: [f32; 3] = lerp3(base, [0.98, 0.96, 0.88], pearl * 0.45);
            (
                col,
                255,
                0.08 * pearl,
                0.66 - pearl * 0.16,
                0.40 + f1 * 0.30,
                [0.0; 3],
            )
        }
        MaterialId::HolystoneBricks => {
            let row_i: i32 = (v * 4.0).floor() as i32;
            let shift: f32 = if row_i % 2 == 0 { 0.0 } else { 0.5 };
            let bx: f32 = (u * 2.0 + shift).fract();
            let by: f32 = (v * 4.0).fract();
            let mortar: bool = bx < 0.04 || by < 0.06;
            let col: [f32; 3] = if mortar {
                [0.54, 0.57, 0.64]
            } else {
                lerp3(
                    [0.78, 0.82, 0.88],
                    [0.94, 0.96, 0.98],
                    f1 * 0.68 + f2 * 0.32,
                )
            };
            (
                col,
                255,
                0.06,
                if mortar { 0.84 } else { 0.58 },
                if mortar { 0.30 } else { 0.64 + f2 * 0.12 },
                [0.0; 3],
            )
        }
        MaterialId::GoldenOakBark => {
            let groove: f32 = tile_fbm(u * 3.2, v * 0.65, 8, 4, seed + 83);
            let sap: bool = groove < 0.32 && f2 > 0.48;
            let col: [f32; 3] = if sap {
                [0.98, 0.82, 0.28]
            } else {
                lerp3([0.42, 0.30, 0.13], [0.64, 0.48, 0.20], groove)
            };
            (
                col,
                255,
                if sap { 0.80 } else { 0.08 },
                if sap { 0.28 } else { 0.80 },
                0.26 + groove * 0.56,
                [0.0; 3],
            )
        }
        MaterialId::GoldenOakPlanks => {
            let seam: bool = (v * 4.0).fract() < 0.045;
            let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 89);
            let col: [f32; 3] = if seam {
                [0.48, 0.34, 0.12]
            } else {
                lerp3([0.72, 0.55, 0.22], [0.94, 0.78, 0.36], grain)
            };
            (
                col,
                255,
                0.24,
                0.56,
                if seam { 0.30 } else { 0.58 + grain * 0.16 },
                [0.0; 3],
            )
        }
        MaterialId::GoldenOakLeaves => {
            let leaf: f32 = smoothstep((0.77 - w1) * 2.6);
            let canopy: f32 = (leaf * 0.64 + f2 * 0.36).clamp(0.0, 1.0);
            let pore: bool = w1 > 0.75 && f2 < 0.28;
            let deep: [f32; 3] = lerp3([0.60, 0.40, 0.08], [0.92, 0.72, 0.18], canopy);
            let col: [f32; 3] = lerp3(deep, [1.0, 0.92, 0.46], f1 * leaf);
            (
                col,
                if pore { 0 } else { 255 },
                0.14,
                0.58,
                0.32 + canopy * 0.52,
                [0.0; 3],
            )
        }
        MaterialId::SkyrootBark => {
            let groove: f32 = tile_fbm(u * 2.8, v * 0.7, 8, 4, seed + 97);
            let col: [f32; 3] = lerp3([0.60, 0.63, 0.58], [0.84, 0.86, 0.80], groove);
            (col, 255, 0.0, 0.78, 0.30 + groove * 0.48, [0.0; 3])
        }
        MaterialId::SkyrootLeaves => {
            let leaf: f32 = smoothstep((0.76 - w1) * 2.6);
            let canopy: f32 = (leaf * 0.62 + f2 * 0.38).clamp(0.0, 1.0);
            let pore: bool = w1 > 0.74 && f2 < 0.30;
            let col: [f32; 3] = lerp3([0.22, 0.60, 0.56], [0.58, 0.90, 0.84], canopy);
            (
                col,
                if pore { 0 } else { 255 },
                0.0,
                0.66,
                0.32 + canopy * 0.50,
                [0.0; 3],
            )
        }
        MaterialId::BlueAercloud => {
            let puff: f32 = f1 * 0.68 + f2 * 0.32;
            let col: [f32; 3] = lerp3([0.52, 0.82, 0.99], [0.86, 0.96, 1.0], puff);
            (col, 178, 0.0, 0.62, 0.44 + puff * 0.22, [0.0; 3])
        }
        MaterialId::GoldAercloud => {
            let puff: f32 = f1 * 0.68 + f2 * 0.32;
            let col: [f32; 3] = lerp3([0.96, 0.80, 0.38], [1.0, 0.96, 0.74], puff);
            (col, 186, 0.06, 0.54, 0.44 + puff * 0.22, [0.0; 3])
        }
        MaterialId::AmbrosiumOre => {
            let vein: bool = w1 < 0.27 && f2 > 0.48;
            let col: [f32; 3] = if vein {
                [1.0, 0.84, 0.22]
            } else {
                lerp3([0.70, 0.73, 0.78], [0.86, 0.88, 0.92], f1)
            };
            let em: [f32; 3] = if vein { [1.0, 0.78, 0.18] } else { [0.0; 3] };
            (
                col,
                255,
                0.10,
                if vein { 0.24 } else { 0.68 },
                if vein { 0.76 } else { 0.44 + f1 * 0.22 },
                em,
            )
        }
        MaterialId::ZaniteOre => {
            let gem: bool = w1 < 0.26 && f2 > 0.50;
            let col: [f32; 3] = if gem {
                [0.62, 0.24, 0.90]
            } else {
                lerp3([0.70, 0.73, 0.78], [0.86, 0.88, 0.92], f1)
            };
            (
                col,
                255,
                if gem { 0.22 } else { 0.0 },
                if gem { 0.16 } else { 0.68 },
                if gem { 0.78 } else { 0.44 + f1 * 0.22 },
                [0.0; 3],
            )
        }
        MaterialId::GravititeOre => {
            let vein: bool = w1 < 0.25 && f2 > 0.50;
            let col: [f32; 3] = if vein {
                [0.96, 0.44, 0.72]
            } else {
                lerp3([0.70, 0.73, 0.78], [0.86, 0.88, 0.92], f1)
            };
            (
                col,
                255,
                if vein { 0.76 } else { 0.0 },
                if vein { 0.20 } else { 0.68 },
                if vein { 0.78 } else { 0.44 + f1 * 0.22 },
                [0.0; 3],
            )
        }
        MaterialId::AetherMarble => {
            let diag: f32 = ((u * 2.0 + v * 2.0 + f1 * 1.4) * PI).sin().abs();
            let gold_vein: f32 = smoothstep((0.14 - diag) * 12.0);
            let marble: [f32; 3] =
                lerp3([0.88, 0.90, 0.93], [0.98, 0.98, 0.99], f1 * 0.7 + f2 * 0.3);
            let col: [f32; 3] = lerp3(marble, [0.94, 0.80, 0.40], gold_vein * 0.85);
            (
                col,
                255,
                gold_vein * 0.68,
                0.18 + f2 * 0.08,
                0.56 - gold_vein * 0.08,
                [0.0; 3],
            )
        }
        MaterialId::Sunstone => {
            let dx: f32 = u - 0.5;
            let dy: f32 = v - 0.5;
            let rad: f32 = dx.hypot(dy);
            let ang: f32 = dy.atan2(dx);
            let rays: f32 = (ang * 8.0).cos() * 0.5 + 0.5;
            let border: bool = dx.abs() > 0.42 || dy.abs() > 0.42;
            let core: f32 = smoothstep((0.32 - rad) * 4.5);
            let flare: f32 = (core + rays * smoothstep((0.44 - rad) * 3.5) * 0.55).clamp(0.0, 1.0);
            if border {
                (
                    [0.86, 0.68, 0.24],
                    255,
                    0.78,
                    0.30,
                    0.74,
                    [0.24, 0.16, 0.04],
                )
            } else {
                let col: [f32; 3] = lerp3([0.94, 0.58, 0.14], [1.0, 0.96, 0.72], flare);
                (
                    col,
                    255,
                    0.18,
                    0.24,
                    0.46 + flare * 0.32,
                    [1.0, 0.82 * flare + 0.16, 0.36 * flare + 0.06],
                )
            }
        }
        MaterialId::EndPortal => {
            let sx: i32 = (u * 32.0).floor() as i32;
            let sy: i32 = (v * 32.0).floor() as i32;
            let star_h: f32 = hash2i(sx, sy, seed + 101);
            let star: bool = star_h > 0.935;
            let neb: f32 = smoothstep((f1 - 0.50) * 3.0);
            let void_col: [f32; 3] = lerp3([0.02, 0.01, 0.08], [0.16, 0.06, 0.34], neb * 0.65);
            if star {
                let tint: [f32; 3] = if star_h > 0.975 {
                    [0.72, 0.96, 1.0]
                } else if star_h > 0.955 {
                    [1.0, 0.86, 1.0]
                } else {
                    [0.98, 0.94, 0.72]
                };
                (tint, 240, 0.0, 0.08, 0.64, tint)
            } else {
                let em: [f32; 3] = [0.04 + neb * 0.22, 0.02 + neb * 0.08, 0.14 + neb * 0.36];
                (void_col, 236, 0.0, 0.12, 0.45 + f2 * 0.08, em)
            }
        }
        MaterialId::EndStone => {
            let pore: f32 = smoothstep((w1 - 0.24) * 3.4);
            let col: [f32; 3] = lerp3(
                [0.66, 0.68, 0.46],
                [0.90, 0.92, 0.72],
                pore * 0.65 + f1 * 0.35,
            );
            (
                col,
                255,
                0.0,
                0.86,
                0.28 + pore * 0.46 + f2 * 0.10,
                [0.0; 3],
            )
        }
        MaterialId::EndStoneBricks => {
            let row_i: i32 = (v * 4.0).floor() as i32;
            let shift: f32 = if row_i % 2 == 0 { 0.0 } else { 0.5 };
            let bx: f32 = (u * 2.0 + shift).fract();
            let by: f32 = (v * 4.0).fract();
            let mortar: bool = bx < 0.04 || by < 0.06;
            let col: [f32; 3] = if mortar {
                [0.54, 0.56, 0.38]
            } else {
                lerp3(
                    [0.78, 0.80, 0.58],
                    [0.92, 0.94, 0.74],
                    f1 * 0.65 + f2 * 0.35,
                )
            };
            (
                col,
                255,
                0.0,
                if mortar { 0.90 } else { 0.78 },
                if mortar { 0.28 } else { 0.62 + f2 * 0.12 },
                [0.0; 3],
            )
        }
        MaterialId::PurpurBlock => {
            let tx: f32 = (u * 2.0).fract();
            let ty: f32 = (v * 2.0).fract();
            let seam_x: bool = !(0.045..=0.955).contains(&tx);
            let seam_y: bool = !(0.045..=0.955).contains(&ty);
            let seam: bool = seam_x || seam_y;
            let bevel: f32 = smoothstep(tx.min(1.0 - tx).min(ty.min(1.0 - ty)) * 9.0);
            let col: [f32; 3] = if seam {
                [0.36, 0.20, 0.42]
            } else {
                lerp3(
                    [0.56, 0.36, 0.62],
                    [0.78, 0.58, 0.82],
                    bevel * 0.55 + f1 * 0.45,
                )
            };
            (
                col,
                255,
                0.04,
                0.56,
                if seam { 0.26 } else { 0.56 + bevel * 0.22 },
                [0.0; 3],
            )
        }
        MaterialId::ChorusPlant => {
            let scale: f32 = smoothstep(we * 3.6);
            let ring: bool = (v * 4.0).fract() < 0.07;
            let col: [f32; 3] = if ring {
                [0.16, 0.07, 0.22]
            } else {
                lerp3(
                    [0.24, 0.11, 0.32],
                    [0.46, 0.24, 0.54],
                    scale * 0.65 + f2 * 0.35,
                )
            };
            (
                col,
                255,
                0.0,
                0.76,
                if ring { 0.30 } else { 0.44 + scale * 0.34 },
                [0.0; 3],
            )
        }
        MaterialId::ChorusFlower => {
            let dx: f32 = (u - 0.5).abs();
            let dy: f32 = (v - 0.5).abs();
            let center: bool = dx < 0.22 && dy < 0.22;
            let petal: bool = dx < 0.38 && dy < 0.38;
            if center {
                let glow: f32 = 0.72 + f2 * 0.28;
                (
                    [0.74, 0.34, 0.92],
                    255,
                    0.04,
                    0.38,
                    0.74,
                    [glow * 0.74, glow * 0.34, glow],
                )
            } else if petal {
                let col: [f32; 3] = lerp3([0.84, 0.78, 0.90], [0.97, 0.94, 1.0], f1);
                (col, 255, 0.0, 0.62, 0.62, [0.36, 0.26, 0.48])
            } else {
                let col: [f32; 3] = lerp3([0.36, 0.16, 0.44], [0.56, 0.30, 0.64], f1);
                (col, 255, 0.0, 0.72, 0.46, [0.08, 0.04, 0.14])
            }
        }
        MaterialId::EndRod => {
            let cap: bool = v > 0.80;
            if cap {
                let col: [f32; 3] = lerp3([0.40, 0.22, 0.46], [0.58, 0.36, 0.66], f1);
                (col, 255, 0.18, 0.46, 0.70, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.92, 0.88, 0.98], [1.0, 0.98, 1.0], f2);
                (col, 255, 0.0, 0.20, 0.62, [0.94, 0.88, 1.0])
            }
        }
        MaterialId::EndPortalFrame | MaterialId::EndPortalFrameLit => {
            let lit: bool = matches!(mat, MaterialId::EndPortalFrameLit);
            let eye_r: f32 = (u - 0.5).hypot(v - 0.26);
            let jade_top: bool = v < 0.42;
            let border: bool = (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.44;
            if lit && eye_r < 0.18 {
                let slit: bool = (u - 0.5).abs() < 0.035 && (v - 0.26).abs() < 0.12;
                let col: [f32; 3] = if slit {
                    [0.88, 1.0, 0.72]
                } else {
                    [0.16, 0.90, 0.56]
                };
                (col, 255, 0.12, 0.14, 0.84, [0.24, 0.98, 0.62])
            } else if jade_top {
                let col: [f32; 3] = if border {
                    [0.12, 0.34, 0.34]
                } else {
                    lerp3([0.16, 0.48, 0.46], [0.28, 0.68, 0.62], f1 * 0.6 + f2 * 0.4)
                };
                (
                    col,
                    255,
                    0.16,
                    0.44,
                    if border { 0.44 } else { 0.68 },
                    [0.0; 3],
                )
            } else {
                let col: [f32; 3] = lerp3([0.70, 0.72, 0.50], [0.86, 0.88, 0.66], f1);
                (col, 255, 0.0, 0.80, 0.50 + f2 * 0.14, [0.0; 3])
            }
        }
        MaterialId::EndCrystal => {
            let dx: f32 = (u - 0.5).abs();
            let dy: f32 = (v - 0.5).abs();
            let border: bool = dx > 0.40 || dy > 0.40;
            let cage: bool = border || (dx - dy).abs() < 0.045;
            if cage {
                (
                    [0.16, 0.10, 0.22],
                    255,
                    0.74,
                    0.28,
                    0.76,
                    [0.14, 0.04, 0.22],
                )
            } else {
                let facet: f32 = smoothstep(we * 3.0);
                let col: [f32; 3] = lerp3([0.92, 0.30, 0.98], [1.0, 0.92, 1.0], facet);
                (
                    col,
                    255,
                    0.12,
                    0.12,
                    0.52 + facet * 0.30,
                    [1.0, 0.44 + facet * 0.52, 1.0],
                )
            }
        }
        MaterialId::DragonEgg => {
            let spot: bool = w1 < 0.24 && f2 > 0.44;
            let col: [f32; 3] = if spot {
                [0.40, 0.14, 0.58]
            } else {
                lerp3([0.04, 0.02, 0.08], [0.12, 0.07, 0.18], f1)
            };
            (
                col,
                255,
                0.06,
                if spot { 0.48 } else { 0.64 },
                0.42 + we * 0.34,
                [0.0; 3],
            )
        }
        MaterialId::Sculk => {
            let tendril: f32 = 1.0 - smoothstep(we * 5.2);
            let star: bool = w1 < 0.16 && f2 > 0.56;
            let glow: f32 = if star { 1.0 } else { tendril * 0.68 };
            let base: [f32; 3] = lerp3([0.02, 0.05, 0.09], [0.06, 0.14, 0.18], f1);
            let col: [f32; 3] = lerp3(base, [0.08, 0.90, 0.94], glow);
            let em: [f32; 3] = [0.04 * glow, 0.78 * glow, 0.88 * glow];
            (
                col,
                255,
                0.06,
                0.42 + (1.0 - glow) * 0.34,
                0.38 + glow * 0.32,
                em,
            )
        }
        MaterialId::MossBlock => {
            let tuft: f32 = tile_fbm(u * 2.5, v * 2.5, 16, 3, seed + 109);
            let col: [f32; 3] = lerp3(
                [0.16, 0.42, 0.11],
                [0.44, 0.74, 0.22],
                tuft * 0.62 + f1 * 0.38,
            );
            (col, 255, 0.0, 0.90, 0.34 + tuft * 0.46, [0.0; 3])
        }
        MaterialId::Bookshelf => {
            let outer_shelf: bool = v < 0.11 || v > 0.89;
            let shelf: bool = outer_shelf || (v - 0.50).abs() < 0.05;
            if shelf {
                let col: [f32; 3] = lerp3([0.46, 0.33, 0.19], [0.62, 0.47, 0.29], f1);
                (col, 255, 0.0, 0.76, 0.66, [0.0; 3])
            } else {
                let book_id: i32 = (u * 10.0).floor() as i32 + if v > 0.5 { 13 } else { 0 };
                let bx: f32 = (u * 10.0).fract();
                let gap: bool = bx < 0.08 || (v < 0.16) || (v > 0.55 && v < 0.60);
                let foil: bool = ((v - 0.25).abs() < 0.025 || (v - 0.72).abs() < 0.025) && !gap;
                if gap {
                    ([0.14, 0.10, 0.07], 255, 0.0, 0.92, 0.24, [0.0; 3])
                } else if foil {
                    ([0.92, 0.78, 0.32], 255, 0.82, 0.30, 0.62, [0.0; 3])
                } else {
                    let palette: [[f32; 3]; 6] = [
                        [0.68, 0.16, 0.16],
                        [0.18, 0.36, 0.68],
                        [0.18, 0.52, 0.28],
                        [0.72, 0.52, 0.18],
                        [0.52, 0.22, 0.62],
                        [0.20, 0.54, 0.58],
                    ];
                    let base: [f32; 3] = palette[(book_id.rem_euclid(6)) as usize];
                    let col: [f32; 3] = lerp3(base, [0.92, 0.88, 0.78], f2 * 0.16);
                    (col, 255, 0.0, 0.74, 0.54, [0.0; 3])
                }
            }
        }
        MaterialId::EnchantingTable => {
            let cloth: bool = (u - 0.5).abs() < 0.34 && (v - 0.5).abs() < 0.34;
            let trim: bool = cloth && ((u - 0.5).abs() > 0.29 || (v - 0.5).abs() > 0.29);
            let corner_gem: bool = (u - 0.5).abs() > 0.36 && (v - 0.5).abs() > 0.36;
            if corner_gem {
                (
                    [0.28, 0.88, 0.96],
                    255,
                    0.24,
                    0.14,
                    0.76,
                    [0.18, 0.72, 0.88],
                )
            } else if trim {
                (
                    [0.96, 0.80, 0.30],
                    255,
                    0.84,
                    0.28,
                    0.68,
                    [0.56, 0.42, 0.12],
                )
            } else if cloth {
                let col: [f32; 3] = lerp3([0.52, 0.06, 0.12], [0.74, 0.12, 0.18], f1);
                (col, 255, 0.0, 0.84, 0.60, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.07, 0.05, 0.13], [0.18, 0.12, 0.26], f1);
                (col, 255, 0.08, 0.28, 0.46, [0.0; 3])
            }
        }
        MaterialId::BrewingStand => {
            let base: bool = v > 0.78;
            let rod: bool = (u - 0.5).abs() < 0.07 && v > 0.14 && v <= 0.78;
            let arm: bool = (v - 0.38).abs() < 0.055 && u > 0.18 && u < 0.82;
            let flask_l: bool = (u - 0.24).hypot(v - 0.60) < 0.13;
            let flask_r: bool = (u - 0.76).hypot(v - 0.60) < 0.13;
            if rod || arm {
                ([0.82, 0.64, 0.26], 255, 0.86, 0.28, 0.76, [0.0; 3])
            } else if flask_l {
                ([0.92, 0.26, 0.52], 255, 0.08, 0.16, 0.68, [0.0; 3])
            } else if flask_r {
                ([0.24, 0.78, 0.94], 255, 0.08, 0.16, 0.68, [0.0; 3])
            } else if base {
                let col: [f32; 3] = lerp3([0.30, 0.32, 0.36], [0.46, 0.48, 0.52], f1);
                (col, 255, 0.12, 0.76, 0.60, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.16, 0.17, 0.20], [0.24, 0.25, 0.28], f2);
                (col, 255, 0.22, 0.62, 0.34, [0.0; 3])
            }
        }
        MaterialId::Anvil => {
            let top_lip: bool = v < 0.24;
            let waist: bool = v > 0.38 && v < 0.72 && (u - 0.5).abs() > 0.28;
            let col: [f32; 3] = if top_lip {
                lerp3([0.26, 0.28, 0.32], [0.40, 0.42, 0.46], f2)
            } else if waist {
                [0.10, 0.11, 0.13]
            } else {
                lerp3([0.16, 0.17, 0.20], [0.28, 0.30, 0.34], f1)
            };
            (
                col,
                255,
                0.86,
                0.38 + f2 * 0.12,
                if waist { 0.26 } else { 0.66 },
                [0.0; 3],
            )
        }
        MaterialId::SmithingTable => {
            let plate: bool = v < 0.30;
            let rivet: bool = plate
                && ((u - 0.14).abs() < 0.04 || (u - 0.86).abs() < 0.04)
                && (v - 0.15).abs() < 0.04;
            let hammer: bool = !plate && (u - 0.5).abs() < 0.12 && v > 0.44 && v < 0.76;
            if rivet {
                ([0.62, 0.66, 0.72], 255, 0.90, 0.24, 0.80, [0.0; 3])
            } else if plate {
                let col: [f32; 3] = lerp3([0.18, 0.20, 0.25], [0.30, 0.33, 0.39], f1);
                (col, 255, 0.82, 0.36, 0.72, [0.0; 3])
            } else if hammer {
                ([0.52, 0.56, 0.62], 255, 0.80, 0.34, 0.66, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.26, 0.12, 0.14], [0.38, 0.19, 0.20], f1);
                (col, 255, 0.0, 0.78, 0.52, [0.0; 3])
            }
        }
        MaterialId::Stonecutter => {
            let blade_r: f32 = (u - 0.5).hypot(v - 0.42);
            let tooth: f32 = ((v - 0.42).atan2(u - 0.5) * 16.0).sin() * 0.025;
            let in_blade: bool = v <= 0.44 && blade_r < 0.28 + tooth;
            if in_blade {
                let col: [f32; 3] = lerp3([0.66, 0.70, 0.76], [0.90, 0.94, 0.98], f2);
                (col, 255, 0.92, 0.22, 0.80, [0.0; 3])
            } else if v > 0.42 {
                let seam: bool = (v - 0.46).abs() < 0.03;
                let col: [f32; 3] = if seam {
                    [0.34, 0.35, 0.38]
                } else {
                    lerp3([0.48, 0.49, 0.52], [0.64, 0.65, 0.68], f1)
                };
                (col, 255, 0.0, 0.80, 0.60, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.36, 0.37, 0.40], [0.48, 0.49, 0.52], f1);
                (col, 255, 0.14, 0.72, 0.40, [0.0; 3])
            }
        }
        MaterialId::BlastFurnace => {
            let louver: bool =
                u > 0.18 && u < 0.82 && v > 0.14 && v < 0.36 && ((v * 18.0).fract() < 0.45);
            let grate: bool = u > 0.18 && u < 0.82 && v > 0.52 && v < 0.86;
            let bar: bool = grate && ((u * 10.0).fract() < 0.28);
            if grate && !bar {
                let glow: f32 = 0.78 + f2 * 0.22;
                (
                    [1.0, 0.58, 0.14],
                    255,
                    0.0,
                    0.28,
                    0.22,
                    [glow, glow * 0.54, glow * 0.12],
                )
            } else if louver {
                ([0.12, 0.13, 0.15], 255, 0.54, 0.52, 0.26, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.22, 0.24, 0.27], [0.36, 0.38, 0.42], f1);
                (col, 255, 0.74, 0.42, 0.66, [0.0; 3])
            }
        }
        MaterialId::Smoker => {
            let timber_frame: bool = (u - 0.5).abs() > 0.38 || v < 0.14;
            let hearth: bool = u > 0.22 && u < 0.78 && v > 0.50 && v < 0.86;
            if hearth {
                let glow: f32 = 0.68 + f2 * 0.32;
                (
                    [0.98, 0.42, 0.12],
                    255,
                    0.0,
                    0.36,
                    0.24,
                    [glow, glow * 0.42, glow * 0.10],
                )
            } else if timber_frame {
                let col: [f32; 3] = lerp3([0.30, 0.20, 0.12], [0.46, 0.32, 0.19], f1);
                (col, 255, 0.0, 0.82, 0.68, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.36, 0.37, 0.39], [0.52, 0.53, 0.55], f1);
                (col, 255, 0.0, 0.86, 0.56, [0.0; 3])
            }
        }
        MaterialId::Beacon => {
            let glass_frame: bool = (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.42;
            let plinth: bool = v > 0.76 && (u - 0.5).abs() < 0.36;
            let core_d: f32 = (u - 0.5).hypot(v - 0.44);
            if plinth {
                ([0.08, 0.06, 0.14], 255, 0.12, 0.28, 0.66, [0.0; 3])
            } else if glass_frame {
                (
                    [0.64, 0.90, 0.98],
                    255,
                    0.24,
                    0.10,
                    0.72,
                    [0.22, 0.54, 0.66],
                )
            } else {
                let core: f32 = smoothstep((0.34 - core_d) * 3.8);
                let col: [f32; 3] = lerp3([0.28, 0.84, 0.94], [0.96, 1.0, 1.0], core);
                (
                    col,
                    255,
                    0.10,
                    0.12,
                    0.52 + core * 0.30,
                    [0.46 + core * 0.54, 0.94, 1.0],
                )
            }
        }
        MaterialId::EnderChest => {
            let rim: bool =
                (u - 0.5).abs() > 0.42 || (v - 0.5).abs() > 0.42 || (v - 0.34).abs() < 0.03;
            let clasp: bool = (u - 0.5).abs() < 0.085 && v > 0.25 && v < 0.48;
            if clasp {
                (
                    [0.22, 0.94, 0.74],
                    255,
                    0.34,
                    0.18,
                    0.82,
                    [0.24, 0.96, 0.78],
                )
            } else if rim {
                ([0.04, 0.08, 0.10], 255, 0.32, 0.38, 0.44, [0.0; 3])
            } else {
                let col: [f32; 3] = lerp3([0.06, 0.14, 0.17], [0.14, 0.27, 0.30], f1);
                (col, 255, 0.16, 0.44, 0.58 + f2 * 0.10, [0.02, 0.12, 0.14])
            }
        }
        MaterialId::ShulkerBox => {
            let lid_seam: bool = (v - 0.48).abs() < 0.035;
            let border: bool = (u - 0.5).abs() > 0.40 || (v - 0.5).abs() > 0.40;
            let motif: bool = ((u - 0.5).abs() - 0.24).abs() < 0.035 && (v - 0.5).abs() < 0.26;
            let col: [f32; 3] = if lid_seam {
                [0.24, 0.10, 0.34]
            } else if border || motif {
                lerp3([0.56, 0.28, 0.68], [0.72, 0.44, 0.82], f2)
            } else {
                lerp3([0.44, 0.19, 0.56], [0.60, 0.32, 0.72], f1)
            };
            (
                col,
                255,
                0.10,
                0.52,
                if lid_seam { 0.24 } else { 0.62 },
                [0.0; 3],
            )
        }
        MaterialId::Campfire => {
            let log_h: bool =
                (v > 0.66 && v < 0.90) || (v > 0.38 && v < 0.56 && (u - 0.5).abs() > 0.14);
            let flame: f32 = smoothstep((0.36 - (u - 0.5).hypot((v - 0.34) * 0.75)) * 3.8);
            if log_h {
                let charred: bool = (u - 0.5).abs() < 0.22;
                let col: [f32; 3] = if charred {
                    [0.14, 0.10, 0.09]
                } else {
                    lerp3([0.30, 0.19, 0.11], [0.46, 0.31, 0.18], f1)
                };
                (col, 255, 0.0, 0.86, 0.68, [0.0; 3])
            } else if flame > 0.15 {
                let col: [f32; 3] = lerp3([1.0, 0.36, 0.06], [1.0, 0.92, 0.46], flame);
                (
                    col,
                    255,
                    0.0,
                    0.24,
                    0.48 + flame * 0.26,
                    [flame, flame * 0.66, flame * 0.16],
                )
            } else {
                let coal: [f32; 3] = lerp3([0.16, 0.06, 0.04], [0.84, 0.24, 0.05], f2 * 0.6);
                (coal, 255, 0.0, 0.78, 0.34, [0.42 * f2, 0.12 * f2, 0.02])
            }
        }
        MaterialId::RedstoneBlock => {
            let bevel: f32 = smoothstep(u.min(1.0 - u).min(v.min(1.0 - v)) * 8.0);
            let pulse: f32 = smoothstep(we * 3.2);
            let col: [f32; 3] = lerp3(
                [0.48, 0.04, 0.04],
                [0.98, 0.20, 0.14],
                bevel * 0.65 + pulse * 0.35,
            );
            let em: [f32; 3] = [0.62 + pulse * 0.38, 0.08 + pulse * 0.08, 0.05];
            (col, 255, 0.14, 0.30, 0.38 + bevel * 0.38, em)
        }
        MaterialId::Piston => {
            if v < 0.22 {
                let col: [f32; 3] = lerp3([0.50, 0.36, 0.20], [0.66, 0.50, 0.30], f1);
                (col, 255, 0.0, 0.76, 0.66, [0.0; 3])
            } else if v < 0.34 {
                let col: [f32; 3] = lerp3([0.46, 0.48, 0.52], [0.64, 0.68, 0.72], f2);
                (col, 255, 0.84, 0.34, 0.74, [0.0; 3])
            } else {
                let slot: bool = (u - 0.5).abs() < 0.08 && v > 0.48 && v < 0.82;
                let col: [f32; 3] = if slot {
                    [0.18, 0.18, 0.20]
                } else {
                    lerp3([0.36, 0.37, 0.39], [0.54, 0.55, 0.58], f1)
                };
                (
                    col,
                    255,
                    0.12,
                    0.82,
                    if slot { 0.30 } else { 0.58 },
                    [0.0; 3],
                )
            }
        }
        MaterialId::Rail => {
            let steel: bool = (u - 0.22).abs() < 0.065 || (u - 0.78).abs() < 0.065;
            let tie: bool = (v * 4.0).fract() < 0.34 && u > 0.08 && u < 0.92;
            if steel {
                let col: [f32; 3] = lerp3([0.62, 0.66, 0.72], [0.88, 0.92, 0.96], f2);
                (col, 255, 0.90, 0.26, 0.80, [0.0; 3])
            } else if tie {
                let col: [f32; 3] = lerp3([0.38, 0.26, 0.14], [0.54, 0.39, 0.23], f1);
                (col, 255, 0.0, 0.80, 0.54, [0.0; 3])
            } else {
                ([0.0; 3], 0, 0.0, 0.9, 0.0, [0.0; 3])
            }
        }
        MaterialId::EmeraldOre => {
            let gem: bool = w1 < 0.24 && f2 > 0.52;
            let col: [f32; 3] = if gem {
                [0.10, 0.86, 0.36]
            } else {
                lerp3([0.40, 0.41, 0.43], [0.54, 0.55, 0.57], f1)
            };
            (
                col,
                255,
                if gem { 0.16 } else { 0.0 },
                if gem { 0.12 } else { 0.84 },
                if gem { 0.78 } else { 0.45 + f1 * 0.20 },
                [0.0; 3],
            )
        }
    }
}

/// Synthesizes a seamless natural 5-map PBR texture bundle for `mat`.
///
/// # Arguments
///
/// - `MaterialId` - Target PBR material variant.
///
/// # Returns
///
/// - `RawPbrSet` - Synthesized albedo, MR, normal, AO, and emissive buffers.
fn synthesize_material(mat: MaterialId) -> RawPbrSet {
    let s: usize = PBR_TEX_SIZE;
    let mut albedo: Vec<u8> = vec![0_u8; s * s * 4];
    let mut mr: Vec<u8> = vec![0_u8; s * s * 4];
    let mut emissive: Vec<u8> = vec![0_u8; s * s * 4];
    let mut height: Vec<f32> = vec![0.5_f32; s * s];
    let seed: u32 = (mat.index() as u32 + 1) * 7919;
    let normal_strength: f32 = match mat {
        MaterialId::Water | MaterialId::HeavenPortal => 0.08,
        MaterialId::Glass
        | MaterialId::Ice
        | MaterialId::Snow
        | MaterialId::BlueAercloud
        | MaterialId::GoldAercloud
        | MaterialId::EndPortal => 0.28,
        MaterialId::OakLeaves
        | MaterialId::CherryLeaves
        | MaterialId::BirchLeaves
        | MaterialId::SpruceLeaves
        | MaterialId::GoldenOakLeaves
        | MaterialId::SkyrootLeaves => 1.15,
        MaterialId::Cobblestone
        | MaterialId::Deepslate
        | MaterialId::TuffBricks
        | MaterialId::Netherrack
        | MaterialId::Basalt
        | MaterialId::NetherBricks
        | MaterialId::HolystoneBricks
        | MaterialId::EndStoneBricks
        | MaterialId::AncientDebris => 1.55,
        _ => 1.05,
    };
    for y in 0..s {
        let v: f32 = y as f32 / s as f32;
        for x in 0..s {
            let u: f32 = x as f32 / s as f32;
            let idx: usize = y * s + x;
            let off: usize = idx * 4;
            let f1: f32 = tile_fbm(u, v, 8, 4, seed);
            let f2: f32 = tile_fbm(u, v, 24, 3, seed ^ 0xA5A5);
            let worley: (f32, f32) = tile_worley(u, v, 8, seed ^ 0x3311);
            let (rgb, alpha, metallic, rough, h_val, em_rgb): (
                [f32; 3],
                u8,
                f32,
                f32,
                f32,
                [f32; 3],
            ) = eval_material_texel(mat, u, v, f1, f2, worley, seed);
            let p_albedo: [u8; 4] = pack_rgba(rgb, alpha);
            let p_mr: [u8; 4] = pack_mr(metallic, rough);
            let p_em: [u8; 4] = pack_rgba(em_rgb, 255);
            albedo[off..off + 4].copy_from_slice(&p_albedo);
            mr[off..off + 4].copy_from_slice(&p_mr);
            emissive[off..off + 4].copy_from_slice(&p_em);
            height[idx] = h_val;
        }
    }
    RawPbrSet::from_fields(albedo, mr, &height, normal_strength, emissive)
}

/// Builds the GPU `PrincipledMaterial3D` descriptor for `mat`.
///
/// # Arguments
///
/// - `MaterialId` - Target PBR material variant.
///
/// # Returns
///
/// - `GpuMaterialData3D` - Packed GPU material descriptor.
fn build_principled_material(mat: MaterialId) -> GpuMaterialData3D {
    let base: u32 = (mat.index() as u32) * 5;
    let mut m: PrincipledMaterial3D = PrincipledMaterial3D::default();
    m.set_name(format!("Pbr_{:?}", mat));
    m.set_base_color_factor([1.0, 1.0, 1.0, 1.0]);
    m.set_base_color_texture(Some(TextureSlot3D::from_index(base, 0)));
    m.set_metallic_factor(1.0);
    m.set_roughness_factor(1.0);
    m.set_metallic_roughness_texture(Some(TextureSlot3D::from_index(base + 1, 0)));
    m.set_normal_texture(Some(TextureSlot3D::from_index(base + 2, 0)));
    let normal_scale: f32 = if matches!(mat, MaterialId::Water) {
        0.10
    } else if mat.is_translucent() {
        0.48
    } else if mat.is_alpha_mask() {
        0.68
    } else {
        0.82
    };
    m.set_normal_scale(normal_scale);
    m.set_occlusion_texture(Some(TextureSlot3D::from_index(base + 3, 0)));
    m.set_occlusion_strength(if matches!(mat, MaterialId::Water) {
        0.0
    } else if mat.is_translucent() {
        0.22
    } else {
        0.62
    });
    m.set_specular_factor(if mat.is_translucent() { 1.0 } else { 0.45 });
    if mat.is_emissive() {
        m.set_emissive_factor([1.0, 1.0, 1.0]);
        m.set_emissive_strength(match mat {
            MaterialId::Lava => 3.6,
            MaterialId::Glowstone => 3.8,
            MaterialId::Lantern => 5.2,
            MaterialId::Torch => 5.6,
            MaterialId::SoulTorch => 5.4,
            MaterialId::FurnaceLitFront | MaterialId::BlastFurnace => 3.6,
            MaterialId::Smoker => 3.0,
            MaterialId::RedstoneOre => 1.4,
            MaterialId::RedstoneBlock => 2.4,
            MaterialId::Amethyst => 1.6,
            MaterialId::NetherPortal => 4.2,
            MaterialId::HeavenPortal => 4.6,
            MaterialId::EndPortal => 3.8,
            MaterialId::MagmaBlock => 4.2,
            MaterialId::Sunstone => 5.4,
            MaterialId::Beacon => 5.8,
            MaterialId::EndCrystal => 5.6,
            MaterialId::EndRod => 4.8,
            MaterialId::Campfire => 4.4,
            MaterialId::EndPortalFrameLit => 3.2,
            MaterialId::AmbrosiumOre => 2.8,
            MaterialId::ChorusFlower => 2.6,
            MaterialId::Sculk => 2.2,
            MaterialId::EnderChest => 2.0,
            MaterialId::EnchantingTable => 1.8,
            _ => 2.2,
        });
        m.set_emissive_texture(Some(TextureSlot3D::from_index(base + 4, 0)));
    } else {
        m.set_emissive_factor([0.0, 0.0, 0.0]);
        m.set_emissive_strength(0.0);
        m.set_emissive_texture(None);
    }
    if mat.is_translucent() {
        m.set_alpha_mode(AlphaMode3D::Blend);
        m.set_double_sided(true);
        m.set_ior(match mat {
            MaterialId::Water => 1.333,
            MaterialId::Ice => 1.309,
            _ => 1.52,
        });
        m.set_clearcoat_factor(if matches!(mat, MaterialId::Ice) {
            0.65
        } else {
            0.92
        });
        m.set_clearcoat_roughness_factor(if matches!(mat, MaterialId::Ice) {
            0.14
        } else {
            0.03
        });
    } else if mat.is_alpha_mask() {
        m.set_alpha_mode(AlphaMode3D::Mask);
        m.set_alpha_cutoff(0.45);
        m.set_double_sided(true);
        m.set_ior(1.45);
    } else {
        m.set_alpha_mode(AlphaMode3D::Opaque);
        m.set_ior(match mat {
            MaterialId::Amethyst
            | MaterialId::DiamondOre
            | MaterialId::EmeraldOre
            | MaterialId::ZaniteOre
            | MaterialId::EndCrystal
            | MaterialId::Beacon => 1.62,
            MaterialId::Copper
            | MaterialId::GoldOre
            | MaterialId::NetherGoldOre
            | MaterialId::GravititeOre
            | MaterialId::AncientDebris => 1.80,
            _ => 1.50,
        });
        if matches!(
            mat,
            MaterialId::Amethyst
                | MaterialId::Copper
                | MaterialId::Obsidian
                | MaterialId::AetherMarble
                | MaterialId::EndCrystal
                | MaterialId::Beacon
                | MaterialId::ZaniteOre
                | MaterialId::GravititeOre
                | MaterialId::EmeraldOre
        ) {
            m.set_clearcoat_factor(0.48);
            m.set_clearcoat_roughness_factor(0.14);
        }
    }
    m.to_gpu_data()
}

/// Appends the full PBR mipmap chain for a single material into `uploads`.
///
/// # Arguments
///
/// - `&mut Vec<GpuTextureMipUpload>` - Destination mipmap upload buffer.
/// - `MaterialId` - Material identifier to synthesize.
fn push_material_uploads(uploads: &mut Vec<GpuTextureMipUpload>, mat: MaterialId) {
    let set: RawPbrSet = synthesize_material(mat);
    let base: u32 = (mat.index() as u32) * 5;
    push_mip_chain(uploads, base, true, set.get_albedo().clone());
    push_mip_chain(uploads, base + 1, false, set.get_mr().clone());
    push_mip_chain(uploads, base + 2, false, set.get_normal().clone());
    push_mip_chain(uploads, base + 3, false, set.get_ao().clone());
    if mat.is_emissive() {
        push_mip_chain(uploads, base + 4, true, set.get_emissive().clone());
    }
}

/// Synthesizes all dedicated seamless PBR materials across CPU cores.
///
/// # Arguments
///
/// - `bool` - When `true`, skips CPU texture generation for fast headless tests.
///
/// # Returns
///
/// - `(Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>)` - Material table and mip uploads.
pub(crate) fn build_all_pbr_assets(
    skip_textures: bool,
) -> (Vec<GpuMaterialData3D>, Vec<GpuTextureMipUpload>) {
    let materials: Vec<GpuMaterialData3D> = ALL_MATERIALS
        .iter()
        .map(|mat: &MaterialId| build_principled_material(*mat))
        .collect();
    if skip_textures {
        return (materials, Vec::new());
    }
    #[cfg(target_arch = "wasm32")]
    {
        let mut uploads: Vec<GpuTextureMipUpload> = Vec::with_capacity(MATERIAL_COUNT * 40);
        for &mat in &ALL_MATERIALS {
            push_material_uploads(&mut uploads, mat);
        }
        (materials, uploads)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let workers: usize = available_parallelism()
            .map(|n: NonZeroUsize| n.get().clamp(2, 10))
            .unwrap_or(4);
        let chunk_len: usize = MATERIAL_COUNT.div_ceil(workers);
        let per_worker: Vec<Vec<GpuTextureMipUpload>> = scope(|s: &Scope<'_, '_>| {
            let mut handles: Vec<ScopedJoinHandle<'_, Vec<GpuTextureMipUpload>>> = Vec::new();
            for group in ALL_MATERIALS.chunks(chunk_len) {
                handles.push(s.spawn(move || {
                    let mut local_uploads: Vec<GpuTextureMipUpload> =
                        Vec::with_capacity(group.len() * 40);
                    for &mat in group {
                        push_material_uploads(&mut local_uploads, mat);
                    }
                    local_uploads
                }));
            }
            handles
                .into_iter()
                .map(|h: ScopedJoinHandle<'_, Vec<GpuTextureMipUpload>>| {
                    h.join().unwrap_or_default()
                })
                .collect()
        });
        let total: usize = per_worker.iter().map(Vec::len).sum();
        let mut uploads: Vec<GpuTextureMipUpload> = Vec::with_capacity(total);
        for mut chunk in per_worker {
            uploads.append(&mut chunk);
        }
        (materials, uploads)
    }
}
