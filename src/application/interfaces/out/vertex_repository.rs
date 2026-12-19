use domain::entities::vertex::Vertex;
#[cfg(test)]
use mockall::automock;

#[cfg_attr(test, automock)]
pub trait VertexRepository {
    /// Getter for the vertices
    fn get_vertices(&self) -> Vec<Vertex>;

    /// Getter for the vertex indices
    fn get_vertex_indices(&self) -> Vec<u16>;

    /// Add vertex to the repository
    fn add_vertex(&mut self, vertex: Vertex);

    /// Add indices to the repository
    fn add_vertex_indices(&mut self, indices: &mut Vec<u16>);
}
