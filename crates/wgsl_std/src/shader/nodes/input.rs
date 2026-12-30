//! Shader input nodes
//!
//! Vertex shader inputs and fragment shader inputs

use crate::SHADER_REGISTRY;
use graphy::core::{NodeMetadata, NodeTypes};
use linkme::distributed_slice;

// ============================================================================
// Vertex Inputs
// ============================================================================

#[distributed_slice(SHADER_REGISTRY)]
pub fn vertex_position() -> NodeMetadata {
    NodeMetadata::new("vertex_position", NodeTypes::pure, "Input")
        .with_return_type("vec3<f32>")
        .with_source("vertex_position")
}

#[distributed_slice(SHADER_REGISTRY)]
pub fn vertex_normal() -> NodeMetadata {
    NodeMetadata::new("vertex_normal", NodeTypes::pure, "Input")
        .with_return_type("vec3<f32>")
        .with_source("vertex_normal")
}

#[distributed_slice(SHADER_REGISTRY)]
pub fn vertex_uv() -> NodeMetadata {
    NodeMetadata::new("vertex_uv", NodeTypes::pure, "Input")
        .with_return_type("vec2<f32>")
        .with_source("vertex_uv")
}

/// The colour painted on the mesh's vertices, blended across the triangle:
/// linear red, green and blue, and alpha. White where nothing is painted, and
/// in the standalone preview, which has no mesh of its own.
#[distributed_slice(SHADER_REGISTRY)]
pub fn vertex_color() -> NodeMetadata {
    NodeMetadata::new("vertex_color", NodeTypes::pure, "Input")
        .with_return_type("vec4<f32>")
        .with_source("vertex_color")
}

// ============================================================================
// Fragment Inputs
// ============================================================================

#[distributed_slice(SHADER_REGISTRY)]
pub fn frag_position() -> NodeMetadata {
    NodeMetadata::new("frag_position", NodeTypes::pure, "Input")
        .with_return_type("vec4<f32>")
        .with_source("frag_position")
}

#[distributed_slice(SHADER_REGISTRY)]
pub fn frag_uv() -> NodeMetadata {
    NodeMetadata::new("frag_uv", NodeTypes::pure, "Input")
        .with_return_type("vec2<f32>")
        .with_source("frag_uv")
}

/// The mesh's second UV set (`texCoord: 1` of a glTF texture). A drawer without
/// a second set (the standalone preview) reads the first.
#[distributed_slice(SHADER_REGISTRY)]
pub fn frag_uv1() -> NodeMetadata {
    NodeMetadata::new("frag_uv1", NodeTypes::pure, "Input")
        .with_return_type("vec2<f32>")
        .with_source("frag_uv1")
}

#[distributed_slice(SHADER_REGISTRY)]
pub fn frag_normal() -> NodeMetadata {
    NodeMetadata::new("frag_normal", NodeTypes::pure, "Input")
        .with_return_type("vec3<f32>")
        .with_source("frag_normal")
}

// ============================================================================
// Global Inputs
// ============================================================================

/// Seconds elapsed since the shader started running. Backed by the preview
/// renderer's `uniforms.time` binding — driving any expression with this
/// animates it over time.
#[distributed_slice(SHADER_REGISTRY)]
pub fn time() -> NodeMetadata {
    NodeMetadata::new("time", NodeTypes::pure, "Input")
        .with_return_type("f32")
        .with_source("time")
}
