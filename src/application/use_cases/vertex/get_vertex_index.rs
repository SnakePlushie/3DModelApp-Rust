use crate::{
    dto::vertex::get_vertex_indices_dto::GetVertexIndicesDto,
    interfaces::{
        r#in::{
            presenter_core::Presenter,
            vertex::get_vertex_indices_interface::GetVertexIndicesInterface,
        },
        out::vertex_repository::VertexRepository,
    },
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GetVertexIndicesUseCase<VR> {
    vertex_repository: VR,
}

impl<VR> GetVertexIndicesUseCase<VR>
where
    VR: VertexRepository,
{
    pub fn new(vertex_repository: VR) -> Self {
        Self { vertex_repository }
    }
}

impl<VR> GetVertexIndicesInterface for GetVertexIndicesUseCase<VR>
where
    VR: VertexRepository,
{
    /// Use case to get vertices
    fn execute<T: Presenter<GetVertexIndicesDto>>(&self, presenter: &mut T) {
        presenter.present(GetVertexIndicesDto {
            indices: self.vertex_repository.get_vertex_indices(),
        })
    }
}

#[cfg(test)]
#[path = "../../test/unit/use_cases/vertex/get_vertex_indices_test.rs"]
mod tests;
