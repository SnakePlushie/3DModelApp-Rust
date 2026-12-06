use crate::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::{
        r#in::{presenter_core::Presenter, vertex::get_vertices_interface::GetVerticesInterface},
        out::vertex_repository::VertexRepository,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GetVerticesUseCase<VR> {
    vertex_repository: VR,
}

impl<VR> GetVerticesUseCase<VR>
where
    VR: VertexRepository,
{
    pub fn new(vertex_repository: VR) -> Self {
        Self { vertex_repository }
    }
}

impl<VR> GetVerticesInterface for GetVerticesUseCase<VR>
where
    VR: VertexRepository,
{
    /// Use case to get vertices
    fn execute<T: Presenter<GetVerticesDto>>(&self, presenter: &mut T) {
        presenter.present(GetVerticesDto {
            vertices: self.vertex_repository.get_vertices(),
        })
    }
}

#[cfg(test)]
#[path = "../../test/unit/use_cases/vertex/get_vertices_test.rs"]
mod tests;
