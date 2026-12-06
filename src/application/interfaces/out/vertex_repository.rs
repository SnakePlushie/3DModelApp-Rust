use domain::entities::vertex::Vertex;
#[cfg(test)]
use mockall::automock;

#[cfg_attr(test, automock)]
pub trait VertexRepository {
    fn get_vertices(&self) -> Vec<Vertex>;
    fn get_vertex_indices(&self) -> Vec<u16>;
}
