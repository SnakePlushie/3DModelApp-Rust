use crate::r#in::output::{output::Output, vertex::vertex_output::VertexOutput};

#[derive(Clone, Debug, PartialEq)]
pub struct GetVerticesOutput {
    pub value: Vec<VertexOutput>,
}

impl Output for GetVerticesOutput {}
