use crate::{
    dto::vertex::get_vertices_dto::GetVerticesDto, interfaces::r#in::presenter_core::Presenter,
};

pub trait GetVerticesInterface {
    /// Use case interface to get vertices
    fn execute<T: Presenter<GetVerticesDto>>(&self, presenter: &mut T);
}
