use super::*;

/// Raw 5-map RGBA8 PBR buffers for a single seamless procedural material.
#[derive(CustomDebug, Data, New)]
pub(crate) struct RawPbrSet {
    /// sRGB base color RGBA8 buffer.
    pub(crate) albedo: Vec<u8>,
    /// Linear metallic-roughness RGBA8 buffer (`G = roughness`, `B = metallic`).
    pub(crate) mr: Vec<u8>,
    /// Tangent-space Sobel normal RGBA8 buffer.
    pub(crate) normal: Vec<u8>,
    /// Micro-cavity ambient occlusion RGBA8 buffer.
    pub(crate) ao: Vec<u8>,
    /// sRGB emissive radiance RGBA8 buffer.
    pub(crate) emissive: Vec<u8>,
}

/// Namespace for synthesizing all 120 seamless procedural PBR material assets.
#[derive(Clone, Copy, CustomDebug, Default)]
pub struct PbrMaterialLibrary;
