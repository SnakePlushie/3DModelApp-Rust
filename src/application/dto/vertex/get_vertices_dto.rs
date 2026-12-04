use domain::entities::vertex::Vertex;

use crate::dto::dto::Dto;

#[derive(Debug, PartialEq)]
pub struct GetVerticesDto {
    pub vertices: Vec<Vertex>,
}

impl Dto for GetVerticesDto {}
