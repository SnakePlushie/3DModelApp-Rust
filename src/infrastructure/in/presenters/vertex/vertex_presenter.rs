use domain::entities::vertex::Vertex;

use crate::r#in::output::vertex::vertex_output::VertexOutput;

impl From<Vertex> for VertexOutput {
    fn from(vertex: Vertex) -> Self {
        Self {
            position: [
                vertex.get_position().x,
                vertex.get_position().y,
                vertex.get_position().z,
            ],
            color: [
                vertex.get_color().r,
                vertex.get_color().g,
                vertex.get_color().b,
            ],
            texture_id: *vertex.get_texture_id(),

            texture_coordinates: [
                vertex.get_texture_coordinates().u,
                vertex.get_texture_coordinates().v,
            ],
        }
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/presenters/vertex/vertex_presenter_test.rs"]
pub mod tests;
