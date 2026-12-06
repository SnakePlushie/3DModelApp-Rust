use application::interfaces::out::vertex_repository::VertexRepository;
use domain::{
    entities::vertex::Vertex,
    value_objects::{color::Color, position::Position},
};

#[derive(Clone, Debug, PartialEq)]
pub struct VertexHeapRepository {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl VertexHeapRepository {
    pub fn new() -> Self {
        let vertices = &[
            Vertex::new(
                Position {
                    x: 0.0,
                    y: 0.5,
                    z: 0.0,
                },
                Color {
                    r: 1.0,
                    g: 0.0,
                    b: 0.0,
                },
            ),
            Vertex::new(
                Position {
                    x: -0.5,
                    y: -0.5,
                    z: 0.0,
                },
                Color {
                    r: 0.0,
                    g: 1.0,
                    b: 0.0,
                },
            ),
            Vertex::new(
                Position {
                    x: 0.5,
                    y: -0.5,
                    z: 0.0,
                },
                Color {
                    r: 0.0,
                    g: 0.0,
                    b: 1.0,
                },
            ),
        ];
        let indices = &[0, 1, 4, 1, 2, 4, 2, 3, 4];
        Self {
            vertices: vertices.to_vec(),
            indices: indices.to_vec(),
        }
    }
}

impl VertexRepository for VertexHeapRepository {
    fn get_vertices(&self) -> Vec<Vertex> {
        self.vertices.clone()
    }

    fn get_vertex_indices(&self) -> Vec<u16> {
        self.indices.clone()
    }
}

#[cfg(test)]
#[path = "../../test/unit/out/heap/vertex_heap_repository_test.rs"]
pub mod tests;
