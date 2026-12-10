use crate::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::{
        r#in::{presenter_core::Presenter, vertex::get_vertices_interface::GetVerticesInterface},
        out::vertex_repository::VertexRepository,
    },
};

#[derive(Debug, PartialEq)]
pub struct GetVerticesUseCase<'a, VR>
where
    VR: VertexRepository,
{
    vertex_repository: &'a VR,
}

impl<'a, VR> GetVerticesUseCase<'a, VR>
where
    VR: VertexRepository,
{
    pub fn new(vertex_repository: &'a VR) -> Self {
        Self { vertex_repository }
    }
}

impl<'a, VR> GetVerticesInterface for GetVerticesUseCase<'a, VR>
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
