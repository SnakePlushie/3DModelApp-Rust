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
                    x: -0.0868241,
                    y: 0.49240386,
                    z: 0.0,
                },
                Color {
                    r: 0.5,
                    g: 0.0,
                    b: 0.5,
                },
            ),
            Vertex::new(
                Position {
                    x: -0.49513406,
                    y: 0.06958647,
                    z: 0.0,
                },
                Color {
                    r: 0.5,
                    g: 0.0,
                    b: 0.5,
                },
            ),
            Vertex::new(
                Position {
                    x: -0.21918549,
                    y: -0.44939706,
                    z: 0.0,
                },
                Color {
                    r: 0.5,
                    g: 0.0,
                    b: 0.5,
                },
            ),
            Vertex::new(
                Position {
                    x: 0.35966998,
                    y: -0.3473291,
                    z: 0.0,
                },
                Color {
                    r: 0.5,
                    g: 0.0,
                    b: 0.5,
                },
            ),
            Vertex::new(
                Position {
                    x: 0.44147372,
                    y: 0.2347359,
                    z: 0.0,
                },
                Color {
                    r: 0.5,
                    g: 0.0,
                    b: 0.5,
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

    fn add_vertex(&mut self, vertex: Vertex) {
        self.vertices.push(vertex);
    }
}

#[cfg(test)]
#[path = "../../test/unit/out/heap/vertex_heap_repository_test.rs"]
pub mod tests;
