use bytemuck::{Pod, Zeroable};

use crate::r#in::output::output::Output;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable, PartialEq)]

pub struct VertexOutput {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

impl Output for VertexOutput {}
