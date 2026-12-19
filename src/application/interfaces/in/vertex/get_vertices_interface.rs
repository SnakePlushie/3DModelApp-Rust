use crate::{
    dto::vertex::get_vertices_dto::GetVerticesDto, interfaces::r#in::presenter_core::Presenter,
};

pub trait GetVerticesInterface {
    /// Use case interface to get vertices
    fn execute(&self, presenter: &mut dyn Presenter<GetVerticesDto>);
}
