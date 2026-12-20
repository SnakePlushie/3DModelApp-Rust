use bytemuck::{Pod, Zeroable};

use crate::r#in::output::output::Output;

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct VertexOutput {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub texture_coordinates: [f32; 2],
    pub texture_id: u32,
}

impl Output for VertexOutput {}
