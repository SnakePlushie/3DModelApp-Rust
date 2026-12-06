use crate::{
    dto::vertex::get_vertex_indices_dto::GetVertexIndicesDto,
    interfaces::r#in::presenter_core::Presenter,
};

pub trait GetVertexIndicesInterface {
    /// Use case interface to get vertex indices
    fn execute<T: Presenter<GetVertexIndicesDto>>(&self, presenter: &mut T);
}
