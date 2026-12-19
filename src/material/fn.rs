use super::*;

/// Deterministic 2D integer hash returning a value in `[0.0, 1.0]`.
///
/// # Arguments
/// - `i32` - Grid X index.
/// - `i32` - Grid Y index.
/// - `u32` - Deterministic seed.
///
/// # Returns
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
/// - `f32` - Input parameter.
///
/// # Returns
/// - `f32` - Smoothed value in `[0.0, 1.0]`.
fn smoothstep(t: f32) -> f32 {
    let c: f32 = t.clamp(0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}

/// Scalar linear interpolation.
///
/// # Arguments
/// - `f32` - Start value.
/// - `f32` - End value.
/// - `f32` - Blend factor.
///
/// # Returns
/// - `f32` - Interpolated scalar.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// RGB vector linear interpolation.
///
/// # Arguments
/// - `[f32; 3]` - Start RGB color.
/// - `[f32; 3]` - End RGB color.
/// - `f32` - Blend factor.
///
/// # Returns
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
/// - `[f32; 3]` - Normalized RGB channels in `[0.0, 1.0]`.
/// - `u8` - Alpha channel byte.
///
/// # Returns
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
/// - `f32` - Metallic factor in `[0.0, 1.0]`.
/// - `f32` - Roughness factor in `[0.03, 0.99]`.
///
/// # Returns
/// - `[u8; 4]` - Packed MR texel (`G = roughness`, `B = metallic`).
fn pack_mr(metallic: f32, roughness: f32) -> [u8; 4] {
    let g: u8 = (roughness.clamp(0.03, 0.99) * 255.0).round() as u8;
    let b: u8 = (metallic.clamp(0.0, 1.0) * 255.0).round() as u8;
    [0, g, b, 255]
}

/// Periodic seamless 2D value noise over `[0, 1)^2`.
///
/// # Arguments
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Tile frequency.
/// - `u32` - Seed.
///
/// # Returns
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
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Base frequency.
/// - `u32` - Octave count.
/// - `u32` - Seed.
///
/// # Returns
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
/// - `f32` - Horizontal UV coordinate.
/// - `f32` - Vertical UV coordinate.
/// - `u32` - Cell grid density.
/// - `u32` - Seed.
///
/// # Returns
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
/// - `&[f32]` - Scalar heightfield of size `PBR_TEX_SIZE * PBR_TEX_SIZE`.
/// - `f32` - Normal-map slope strength.
///
/// # Returns
/// - `(Vec<u8>, Vec<u8>)` - Tangent normal RGBA8 buffer and cavity AO RGBA8 buffer.
pub(crate) fn build_maps_from_height(height: &[f32], strength: f32) -> (Vec<u8>, Vec<u8>) {
    let s: usize = PBR_TEX_SIZE;
    let mask: usize = s - 1;
    let mut normal: Vec<u8> = vec![0_u8; s * s * 4];
    let mut ao: Vec<u8> = vec![255_u8; s * s * 4];
    for y in 0..s {
        let ym: usize = (y + s - 1) & mask;
        let yp: usize = (y + 1) & mask;
        let ym2: usize = (y + s - 3) & mask;
        let yp2: usize = (y + 3) & mask;
        for x in 0..s {
            let xm: usize = (x + s - 1) & mask;
            let xp: usize = (x + 1) & mask;
            let xm2: usize = (x + s - 3) & mask;
            let xp2: usize = (x + 3) & mask;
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
            let cavity: f32 = (ring_avg - mc).clamp(0.0, 0.55);
            let ao_u8: u8 = ((1.0 - cavity * 1.45).clamp(0.28, 1.0) * 255.0).round() as u8;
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
/// - `&[u8]` - Source RGBA8 pixel buffer.
/// - `usize` - Source width in pixels.
/// - `usize` - Source height in pixels.
///
/// # Returns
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

/// Generates a full mipmap upload chain for a single 512x512 RGBA8 texture slot.
///
/// # Arguments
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
    let mut levels: Vec<(u32, u32, Vec<u8>)> = Vec::with_capacity(11);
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

/// Synthesizes a 512x512 seamless photorealistic 5-map PBR texture bundle for `mat`.
///
/// # Arguments
/// - `MaterialId` - Target PBR material variant.
///
/// # Returns
/// - `RawPbrSet` - Synthesized albedo, MR, normal, AO, and emissive buffers.
fn synthesize_material(mat: MaterialId) -> RawPbrSet {
    let s: usize = PBR_TEX_SIZE;
    let mut albedo: Vec<u8> = vec![0_u8; s * s * 4];
    let mut mr: Vec<u8> = vec![0_u8; s * s * 4];
    let mut emissive: Vec<u8> = vec![0_u8; s * s * 4];
    let mut height: Vec<f32> = vec![0.5_f32; s * s];
    let seed: u32 = (mat.index() as u32 + 1) * 7919;
    let normal_strength: f32 = match mat {
        MaterialId::Water => 0.45,
        MaterialId::Glass | MaterialId::Ice => 0.35,
        MaterialId::Snow => 0.65,
        MaterialId::CherryLeaves | MaterialId::OakLeaves => 1.9,
        MaterialId::Cobblestone | MaterialId::Deepslate | MaterialId::TuffBricks => 2.6,
        _ => 1.8,
    };
    for y in 0..s {
        let v: f32 = y as f32 / s as f32;
        for x in 0..s {
            let u: f32 = x as f32 / s as f32;
            let idx: usize = y * s + x;
            let off: usize = idx * 4;
            let f1: f32 = tile_fbm(u, v, 8, 4, seed);
            let f2: f32 = tile_fbm(u, v, 24, 3, seed ^ 0xA5A5);
            let (w1, we): (f32, f32) = tile_worley(u, v, 8, seed ^ 0x3311);
            let (rgb, alpha, metallic, rough, h_val, em_rgb): (
                [f32; 3],
                u8,
                f32,
                f32,
                f32,
                [f32; 3],
            ) = match mat {
                MaterialId::GrassTop => {
                    let blade: f32 = tile_fbm(u * 2.0, v * 2.0, 16, 3, seed + 9);
                    let col: [f32; 3] = lerp3(
                        [0.16, 0.44, 0.14],
                        [0.34, 0.68, 0.22],
                        f1 * 0.6 + blade * 0.4,
                    );
                    (
                        col,
                        255,
                        0.0,
                        0.84 - blade * 0.08,
                        0.4 + blade * 0.5,
                        [0.0; 3],
                    )
                }
                MaterialId::GrassSide => {
                    let edge: f32 = 0.22 + f1 * 0.12;
                    if v < edge {
                        let col: [f32; 3] = lerp3([0.18, 0.46, 0.15], [0.32, 0.64, 0.21], f2);
                        (col, 255, 0.0, 0.84, 0.65 + f2 * 0.25, [0.0; 3])
                    } else {
                        let col: [f32; 3] = lerp3([0.28, 0.19, 0.13], [0.42, 0.30, 0.21], f1);
                        (col, 255, 0.0, 0.90, 0.35 + f2 * 0.3, [0.0; 3])
                    }
                }
                MaterialId::Dirt => {
                    let col: [f32; 3] =
                        lerp3([0.26, 0.18, 0.12], [0.44, 0.31, 0.21], f1 * 0.7 + f2 * 0.3);
                    (col, 255, 0.0, 0.91, 0.3 + f1 * 0.5, [0.0; 3])
                }
                MaterialId::Sand => {
                    let ripple: f32 = (v * TAU * 6.0 + f1 * 2.2).sin() * 0.5 + 0.5;
                    let col: [f32; 3] = lerp3(
                        [0.74, 0.66, 0.49],
                        [0.88, 0.81, 0.64],
                        ripple * 0.45 + f2 * 0.55,
                    );
                    (
                        col,
                        255,
                        0.0,
                        0.82,
                        0.4 + ripple * 0.25 + f2 * 0.15,
                        [0.0; 3],
                    )
                }
                MaterialId::Snow => {
                    let joint_x: f32 = ((u * 2.0).fract() - 0.5).abs();
                    let joint_y: f32 = ((v * 4.0).fract() - 0.5).abs();
                    let seam: bool = joint_x > 0.488 || joint_y > 0.482;
                    let base: [f32; 3] = lerp3([0.88, 0.87, 0.85], [0.96, 0.95, 0.93], f1);
                    let col: [f32; 3] = if seam { [0.74, 0.74, 0.73] } else { base };
                    let hv: f32 = if seam { 0.32 } else { 0.62 + f2 * 0.1 };
                    (col, 255, 0.0, 0.54 + f2 * 0.12, hv, [0.0; 3])
                }
                MaterialId::Bedrock => {
                    let col: [f32; 3] = lerp3([0.08, 0.08, 0.09], [0.22, 0.22, 0.24], f1);
                    (col, 255, 0.0, 0.88, 0.2 + w1 * 0.7, [0.0; 3])
                }
                MaterialId::Stone => {
                    let col: [f32; 3] =
                        lerp3([0.36, 0.37, 0.39], [0.54, 0.55, 0.57], f1 * 0.6 + f2 * 0.4);
                    (col, 255, 0.0, 0.72 - f2 * 0.12, 0.35 + f1 * 0.45, [0.0; 3])
                }
                MaterialId::Cobblestone => {
                    let edge: f32 = smoothstep(we * 3.5);
                    let col: [f32; 3] = lerp3(
                        [0.11, 0.11, 0.12],
                        [0.29, 0.28, 0.27],
                        edge * (0.55 + f1 * 0.45),
                    );
                    (
                        col,
                        255,
                        0.04,
                        0.28 + (1.0 - edge) * 0.48,
                        0.15 + edge * 0.75,
                        [0.0; 3],
                    )
                }
                MaterialId::Deepslate => {
                    let tile_row: f32 = (v * 6.0).fract();
                    let tile_col: f32 = (u * 8.0
                        + if ((v * 6.0).floor() as i32) % 2 == 0 {
                            0.0
                        } else {
                            0.5
                        })
                    .fract();
                    let ridge: f32 = smoothstep((tile_col - 0.5).abs() * 2.0);
                    let lip: f32 = smoothstep(tile_row * 6.0);
                    let col: [f32; 3] =
                        lerp3([0.11, 0.13, 0.16], [0.22, 0.25, 0.29], lip * 0.6 + f2 * 0.4);
                    (
                        col,
                        255,
                        0.06,
                        0.46 + f1 * 0.18,
                        0.2 + lip * 0.55 + ridge * 0.18,
                        [0.0; 3],
                    )
                }
                MaterialId::GoldOre => {
                    let vein: bool = w1 < 0.26 && f2 > 0.52;
                    let col: [f32; 3] = if vein {
                        [0.96, 0.76, 0.22]
                    } else {
                        lerp3([0.36, 0.37, 0.39], [0.50, 0.51, 0.53], f1)
                    };
                    (
                        col,
                        255,
                        if vein { 0.92 } else { 0.0 },
                        if vein { 0.22 } else { 0.74 },
                        if vein { 0.78 } else { 0.45 + f1 * 0.2 },
                        [0.0; 3],
                    )
                }
                MaterialId::DiamondOre => {
                    let gem: bool = w1 < 0.24 && f2 > 0.55;
                    let col: [f32; 3] = if gem {
                        [0.28, 0.92, 0.96]
                    } else {
                        lerp3([0.34, 0.35, 0.38], [0.48, 0.50, 0.52], f1)
                    };
                    (
                        col,
                        255,
                        if gem { 0.25 } else { 0.0 },
                        if gem { 0.10 } else { 0.74 },
                        if gem { 0.82 } else { 0.45 + f1 * 0.2 },
                        [0.0; 3],
                    )
                }
                MaterialId::Obsidian => {
                    let col: [f32; 3] =
                        lerp3([0.05, 0.04, 0.09], [0.16, 0.10, 0.24], f1 * 0.5 + we * 0.5);
                    (col, 255, 0.10, 0.18 + f2 * 0.14, 0.3 + we * 0.55, [0.0; 3])
                }
                MaterialId::Amethyst => {
                    let facet: f32 = smoothstep(we * 3.2);
                    let col: [f32; 3] = lerp3(
                        [0.38, 0.14, 0.68],
                        [0.76, 0.46, 0.98],
                        facet * 0.7 + f2 * 0.3,
                    );
                    (
                        col,
                        255,
                        0.12,
                        0.14 + (1.0 - facet) * 0.16,
                        0.25 + facet * 0.65,
                        [0.36 * facet, 0.14 * facet, 0.58 * facet],
                    )
                }
                MaterialId::OakBark => {
                    let groove: f32 = tile_fbm(u * 3.0, v * 0.7, 8, 4, seed + 17);
                    let col: [f32; 3] = lerp3([0.20, 0.13, 0.08], [0.38, 0.26, 0.16], groove);
                    (col, 255, 0.0, 0.86, 0.2 + groove * 0.7, [0.0; 3])
                }
                MaterialId::OakPlanks => {
                    let seam: bool = (v * 4.0).fract() < 0.045;
                    let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 23);
                    let col: [f32; 3] = if seam {
                        [0.22, 0.15, 0.09]
                    } else {
                        lerp3([0.46, 0.32, 0.18], [0.64, 0.47, 0.28], grain)
                    };
                    (
                        col,
                        255,
                        0.0,
                        0.68,
                        if seam { 0.22 } else { 0.55 + grain * 0.2 },
                        [0.0; 3],
                    )
                }
                MaterialId::OakLeaves => {
                    let leaf: f32 = smoothstep((0.76 - w1) * 2.8);
                    let canopy: f32 = (leaf * 0.62 + f2 * 0.38).clamp(0.0, 1.0);
                    let deep: [f32; 3] = lerp3([0.07, 0.22, 0.05], [0.22, 0.52, 0.13], canopy);
                    let col: [f32; 3] = lerp3(deep, [0.40, 0.72, 0.20], f1 * leaf);
                    (
                        col,
                        255,
                        0.0,
                        0.66 - leaf * 0.10,
                        0.25 + canopy * 0.65,
                        [0.0; 3],
                    )
                }
                MaterialId::CherryBark => {
                    let bark: f32 = tile_fbm(u * 2.5, v * 0.8, 8, 4, seed + 31);
                    let col: [f32; 3] = lerp3([0.17, 0.10, 0.11], [0.30, 0.18, 0.19], bark);
                    (col, 255, 0.0, 0.80, 0.25 + bark * 0.6, [0.0; 3])
                }
                MaterialId::CherryPlanks => {
                    let seam: bool = (v * 4.0).fract() < 0.045;
                    let grain: f32 = tile_fbm(u * 0.8, v * 4.0, 8, 3, seed + 37);
                    let col: [f32; 3] = if seam {
                        [0.44, 0.28, 0.29]
                    } else {
                        lerp3([0.78, 0.58, 0.60], [0.92, 0.76, 0.78], grain)
                    };
                    (
                        col,
                        255,
                        0.0,
                        0.62,
                        if seam { 0.24 } else { 0.55 + grain * 0.18 },
                        [0.0; 3],
                    )
                }
                MaterialId::CherryLeaves => {
                    let petal: f32 = smoothstep((0.78 - w1) * 2.8);
                    let canopy: f32 = (petal * 0.64 + f2 * 0.36).clamp(0.0, 1.0);
                    let deep: [f32; 3] = lerp3([0.46, 0.14, 0.28], [0.88, 0.44, 0.60], canopy);
                    let col: [f32; 3] = lerp3(deep, [0.99, 0.82, 0.89], f1 * petal);
                    (
                        col,
                        255,
                        0.0,
                        0.58 - petal * 0.08,
                        0.28 + canopy * 0.64,
                        [0.0; 3],
                    )
                }
                MaterialId::Brick => {
                    let row_i: i32 = (v * 6.0).floor() as i32;
                    let bx: f32 = (u * 3.0 + if row_i % 2 == 0 { 0.0 } else { 0.5 }).fract();
                    let by: f32 = (v * 6.0).fract();
                    let mortar: bool = bx < 0.05 || by < 0.08;
                    let col: [f32; 3] = if mortar {
                        [0.74, 0.72, 0.68]
                    } else {
                        lerp3([0.52, 0.22, 0.16], [0.70, 0.32, 0.23], f1)
                    };
                    (
                        col,
                        255,
                        0.0,
                        if mortar { 0.90 } else { 0.74 },
                        if mortar { 0.25 } else { 0.65 + f2 * 0.15 },
                        [0.0; 3],
                    )
                }
                MaterialId::TuffBricks => {
                    let row_i: i32 = (v * 4.0).floor() as i32;
                    let bx: f32 = (u * 2.0 + if row_i % 2 == 0 { 0.0 } else { 0.5 }).fract();
                    let by: f32 = (v * 4.0).fract();
                    let mortar: bool = bx < 0.038 || by < 0.055;
                    let col: [f32; 3] = if mortar {
                        [0.34, 0.36, 0.38]
                    } else {
                        lerp3([0.50, 0.52, 0.54], [0.66, 0.68, 0.70], f1 * 0.7 + f2 * 0.3)
                    };
                    (
                        col,
                        255,
                        0.0,
                        if mortar { 0.88 } else { 0.66 },
                        if mortar { 0.24 } else { 0.64 + f2 * 0.16 },
                        [0.0; 3],
                    )
                }
                MaterialId::Copper => {
                    let bx: bool = u < 0.06 || u > 0.94;
                    let by: bool = v < 0.06 || v > 0.94;
                    let border: bool = bx || by;
                    let patina: f32 = smoothstep((f1 - 0.62) * 3.5);
                    let base: [f32; 3] =
                        lerp3([0.74, 0.42, 0.26], [0.30, 0.66, 0.56], patina * 0.45);
                    let col: [f32; 3] = if border {
                        lerp3(base, [0.42, 0.22, 0.14], 0.4)
                    } else {
                        base
                    };
                    (
                        col,
                        255,
                        0.86 - patina * 0.3,
                        0.26 + patina * 0.35,
                        if border { 0.38 } else { 0.62 + f2 * 0.1 },
                        [0.0; 3],
                    )
                }
                MaterialId::Lantern => {
                    let bx: bool = u < 0.12 || u > 0.88;
                    let by: bool = v < 0.12 || v > 0.88;
                    let edge: bool = bx || by;
                    let frame: bool = edge || (u - 0.5).abs() < 0.035;
                    if frame {
                        ([0.16, 0.15, 0.14], 255, 0.72, 0.42, 0.72, [0.0; 3])
                    } else {
                        let glow: f32 = 0.84 + f2 * 0.16;
                        (
                            [1.0, 0.86, 0.52],
                            255,
                            0.0,
                            0.18,
                            0.38,
                            [glow, glow * 0.72, glow * 0.26],
                        )
                    }
                }
                MaterialId::Glowstone => {
                    let crystal: f32 = smoothstep(we * 3.0);
                    let col: [f32; 3] = lerp3([0.78, 0.54, 0.22], [1.0, 0.92, 0.64], crystal);
                    (
                        col,
                        255,
                        0.0,
                        0.34,
                        0.3 + crystal * 0.55,
                        [crystal, crystal * 0.84, crystal * 0.42],
                    )
                }
                MaterialId::Lava => {
                    let crust: f32 = smoothstep((f1 - 0.56) * 3.2);
                    let col: [f32; 3] = lerp3([1.0, 0.42, 0.06], [0.24, 0.06, 0.04], crust);
                    let em: [f32; 3] = lerp3([1.0, 0.38, 0.05], [0.12, 0.02, 0.0], crust);
                    (col, 255, 0.0, 0.42 + crust * 0.45, 0.35 + crust * 0.5, em)
                }
                MaterialId::Water => {
                    let wave: f32 = ((u * TAU * 3.0 + f1 * 2.4).sin()
                        + (v * TAU * 4.0 + f2 * 2.0).cos())
                        * 0.25
                        + 0.5;
                    let col: [f32; 3] = lerp3([0.05, 0.20, 0.30], [0.10, 0.32, 0.44], wave);
                    (col, 152, 0.0, 0.03, 0.42 + wave * 0.18, [0.0; 3])
                }
                MaterialId::Glass => {
                    let bx: bool = u < 0.045 || u > 0.955;
                    let by: bool = v < 0.045 || v > 0.955;
                    let frame: bool = bx || by;
                    if frame {
                        ([0.28, 0.34, 0.40], 235, 0.42, 0.28, 0.72, [0.0; 3])
                    } else {
                        let sheen: f32 = smoothstep(1.0 - (u - v).abs() * 2.4) * 0.16;
                        (
                            [0.66 + sheen, 0.84 + sheen * 0.6, 0.96],
                            102,
                            0.04,
                            0.04,
                            0.5,
                            [0.0; 3],
                        )
                    }
                }
                MaterialId::Ice => {
                    let frost: f32 = f1 * 0.6 + we * 0.4;
                    let col: [f32; 3] = lerp3([0.62, 0.84, 0.96], [0.88, 0.96, 1.0], frost);
                    (
                        col,
                        186,
                        0.0,
                        0.08 + frost * 0.12,
                        0.4 + frost * 0.25,
                        [0.0; 3],
                    )
                }
                MaterialId::Tnt => {
                    let band: bool = v > 0.35 && v < 0.65;
                    let col: [f32; 3] = if band {
                        [0.92, 0.90, 0.86]
                    } else {
                        lerp3([0.74, 0.14, 0.12], [0.86, 0.20, 0.16], f2)
                    };
                    (col, 255, 0.0, 0.72, 0.48 + f2 * 0.12, [0.0; 3])
                }
            };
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
/// - `MaterialId` - Target PBR material variant.
///
/// # Returns
/// - `GpuMaterialData3D` - Packed GPU material descriptor.
fn build_principled_material(mat: MaterialId) -> GpuMaterialData3D {
    let base: u32 = (mat.index() as u32) * 5;
    let mut m: PrincipledMaterial3D = PrincipledMaterial3D::default();
    m.set_name(format!("Pbr512_{:?}", mat));
    m.set_base_color_factor([1.0, 1.0, 1.0, 1.0]);
    m.set_base_color_texture(Some(TextureSlot3D::from_index(base, 0)));
    m.set_metallic_factor(1.0);
    m.set_roughness_factor(1.0);
    m.set_metallic_roughness_texture(Some(TextureSlot3D::from_index(base + 1, 0)));
    m.set_normal_texture(Some(TextureSlot3D::from_index(base + 2, 0)));
    m.set_normal_scale(if mat.is_translucent() { 0.72 } else { 1.45 });
    m.set_occlusion_texture(Some(TextureSlot3D::from_index(base + 3, 0)));
    m.set_occlusion_strength(if mat.is_translucent() { 0.35 } else { 0.85 });
    m.set_specular_factor(1.0);
    if mat.is_emissive() {
        m.set_emissive_factor([1.0, 1.0, 1.0]);
        m.set_emissive_strength(match mat {
            MaterialId::Lava => 3.8,
            MaterialId::Glowstone => 3.6,
            MaterialId::Lantern => 4.2,
            MaterialId::Amethyst => 1.8,
            _ => 2.5,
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
        m.set_clearcoat_factor(0.95);
        m.set_clearcoat_roughness_factor(0.03);
    } else {
        m.set_alpha_mode(AlphaMode3D::Opaque);
        m.set_ior(match mat {
            MaterialId::Amethyst | MaterialId::DiamondOre => 1.62,
            MaterialId::Copper | MaterialId::GoldOre => 1.80,
            _ => 1.50,
        });
        if matches!(
            mat,
            MaterialId::Amethyst
                | MaterialId::Copper
                | MaterialId::Obsidian
                | MaterialId::Cobblestone
        ) {
            m.set_clearcoat_factor(0.58);
            m.set_clearcoat_roughness_factor(0.10);
        }
    }
    m.to_gpu_data()
}

/// Appends the full PBR mipmap chain for a single material into `uploads`.
///
/// # Arguments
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

/// Synthesizes all 29 dedicated 512x512 seamless PBR materials across CPU cores.
///
/// # Arguments
/// - `bool` - When `true`, skips CPU texture generation for fast headless tests.
///
/// # Returns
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
        let mut uploads: Vec<GpuTextureMipUpload> = Vec::with_capacity(MATERIAL_COUNT * 45);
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
                        Vec::with_capacity(group.len() * 45);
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
