use std::{cell::RefCell, rc::Rc};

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

#[derive(Clone, Debug, PartialEq)]
pub struct GetVertexIndicesUseCase<VR> {
    vertex_repository: Rc<RefCell<VR>>,
}

impl<VR> GetVertexIndicesUseCase<VR>
where
    VR: VertexRepository,
{
    pub fn new(vertex_repository: Rc<RefCell<VR>>) -> Self {
        Self { vertex_repository }
    }
}

impl<VR> GetVertexIndicesInterface for GetVertexIndicesUseCase<VR>
where
    VR: VertexRepository,
{
    /// Use case to get vertices
    fn execute<P>(&self, presenter: &mut P)
    where
        P: Presenter<GetVertexIndicesDto>,
    {
        presenter.present(GetVertexIndicesDto {
            indices: self.vertex_repository.borrow().get_vertex_indices(),
        })
    }
}

#[cfg(test)]
#[path = "../../test/unit/use_cases/vertex/get_vertex_indices_test.rs"]
mod tests;
