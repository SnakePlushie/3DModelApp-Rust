use crate::r#in::output::output::Output;

#[derive(Clone, Debug, PartialEq)]
pub struct GetVertexIndicesOutput {
    pub value: Vec<u16>,
}

impl Output for GetVertexIndicesOutput {}
