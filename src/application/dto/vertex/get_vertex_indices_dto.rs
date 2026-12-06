use crate::dto::dto::Dto;

#[derive(Debug, PartialEq)]
pub struct GetVertexIndicesDto {
    pub indices: Vec<u16>,
}

impl Dto for GetVertexIndicesDto {}
