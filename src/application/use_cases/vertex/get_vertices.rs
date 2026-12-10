use crate::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::{
        r#in::{presenter_core::Presenter, vertex::get_vertices_interface::GetVerticesInterface},
        out::vertex_repository::VertexRepository,
    },
};

#[derive(Debug, PartialEq)]
pub struct GetVerticesUseCase<'u, VR>
where
    VR: VertexRepository,
{
    vertex_repository: &'u VR,
}

impl<'u, VR> GetVerticesUseCase<'u, VR>
where
    VR: VertexRepository,
{
    pub fn new(vertex_repository: &'u VR) -> Self {
        Self { vertex_repository }
    }
}

impl<'u, VR> GetVerticesInterface for GetVerticesUseCase<'u, VR>
where
    VR: VertexRepository,
{
    /// Use case to get vertices
    fn execute(&self, presenter: &mut dyn Presenter<GetVerticesDto>) {
        presenter.present(GetVerticesDto {
            vertices: self.vertex_repository.get_vertices(),
        })
    }
}

#[cfg(test)]
#[path = "../../test/unit/use_cases/vertex/get_vertices_test.rs"]
mod tests;
