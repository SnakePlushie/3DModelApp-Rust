use application::interfaces::out::vertex_repository::VertexRepository;
use domain::entities::vertex::Vertex;

#[derive(Clone, Debug, PartialEq)]
pub struct VertexHeapRepository {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl VertexHeapRepository {
    pub fn new() -> Self {
        let indices = &[0, 1, 4, 1, 2, 4, 2, 3, 4];
        Self {
            vertices: vec![],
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

    fn add_vertex_indices(&mut self, indices: &mut Vec<u16>) {
        self.indices.append(indices);
    }
}

#[cfg(test)]
#[path = "../../test/unit/out/heap/vertex_heap_repository_test.rs"]
pub mod tests;
