use application::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::r#in::vertex::get_vertices_interface::GetVerticesInterface,
    use_cases::vertex::get_vertices::GetVerticesUseCase,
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

#[derive(Debug, PartialEq)]
pub struct GetVerticesServiceTemplate<'s, U, P> {
    use_case: &'s U,
    presenter: P,
}

pub type GetVerticesService<'s> = GetVerticesServiceTemplate<
    's,
    GetVerticesUseCase<'s, VertexHeapRepository>,
    GetVerticesPresenter,
>;

impl<'s, U, P> GetVerticesServiceTemplate<'s, U, P>
where
    U: GetVerticesInterface,
    P: Presenter<GetVerticesDto, GetVerticesOutput>,
{
    /// Constructor for GetVertices service
    pub fn new(use_case: &'s U, presenter: P) -> Self {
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

impl<'s, U, P> Clone for GetVerticesServiceTemplate<'s, U, P>
where
    P: Presenter<GetVerticesDto, GetVerticesOutput> + Clone,
{
    fn clone(&self) -> Self {
        GetVerticesServiceTemplate {
            use_case: self.use_case,
            presenter: self.presenter.clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/services/vertex/get_vertices_service_test.rs"]
pub mod tests;
