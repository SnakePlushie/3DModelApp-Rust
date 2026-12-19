use application::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::r#in::vertex::get_vertices_interface::GetVerticesInterface,
    use_cases::vertex::get_vertices::GetVerticesUseCase as GetVerticesUseCaseTemplate,
};

use crate::{
    r#in::{
        output::vertex::get_vertices_output::GetVerticesOutput,
        presenters::{
            errors::presenter_error::PresenterError, presenter::Presenter,
            vertex::get_vertices_presenter::GetVerticesPresenter,
        },
    },
    out::heap::vertex_heap_repository::VertexHeapRepository,
};

pub type GetVerticesUseCase = GetVerticesUseCaseTemplate<VertexHeapRepository>;
pub type GetVerticesService = GetVerticesServiceTemplate<GetVerticesUseCase, GetVerticesPresenter>;

#[derive(Clone, Debug, PartialEq)]
pub struct GetVerticesServiceTemplate<U, P> {
    use_case: U,
    presenter: P,
}

impl<U, P> GetVerticesServiceTemplate<U, P>
where
    U: GetVerticesInterface,
    P: Presenter<GetVerticesDto, GetVerticesOutput>,
{
    /// Constructor for GetVertices service
    pub fn new(use_case: U, presenter: P) -> Self {
        Self {
            use_case,
            presenter,
        }
    }

    /// Execute use case and get output
    pub fn get_vertices(&mut self) -> Result<GetVerticesOutput, PresenterError> {
        self.use_case.execute(&mut self.presenter);

        self.presenter.get_output()
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/services/vertex/get_vertices_service_test.rs"]
pub mod tests;
