use std::{cell::RefCell, rc::Rc};

use crate::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::{
        r#in::{presenter_core::Presenter, vertex::get_vertices_interface::GetVerticesInterface},
        out::vertex_repository::VertexRepository,
    },
};

#[derive(Clone, Debug, PartialEq)]
pub struct GetVerticesUseCase<VR>
where
    VR: VertexRepository,
{
    vertex_repository: Rc<RefCell<VR>>,
}

impl<VR> GetVerticesUseCase<VR>
where
    VR: VertexRepository,
{
    pub fn new(vertex_repository: Rc<RefCell<VR>>) -> Self {
        Self { vertex_repository }
    }
}

impl<VR> GetVerticesInterface for GetVerticesUseCase<VR>
where
    VR: VertexRepository,
{
    /// Use case to get vertices
    fn execute(&self, presenter: &mut dyn Presenter<GetVerticesDto>) {
        presenter.present(GetVerticesDto {
            vertices: self.vertex_repository.borrow().get_vertices(),
        })
    }
}

#[cfg(test)]
#[path = "../../test/unit/use_cases/vertex/get_vertices_test.rs"]
mod tests;
