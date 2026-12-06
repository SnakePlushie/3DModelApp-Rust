use application::{
    dto::vertex::get_vertex_indices_dto::GetVertexIndicesDto,
    interfaces::r#in::vertex::get_vertex_indices_interface::GetVertexIndicesInterface,
};

use crate::r#in::{
    output::vertex::get_vertex_indices_output::GetVertexIndicesOutput,
    presenters::{errors::presenter_error::PresenterError, presenter::Presenter},
};

#[derive(Clone, Debug, PartialEq)]
pub struct GetVertexIndicesService<U, P> {
    use_case: U,
    presenter: P,
}

impl<U, P> GetVertexIndicesService<U, P>
where
    U: GetVertexIndicesInterface,
    P: Presenter<GetVertexIndicesDto, GetVertexIndicesOutput>,
{
    /// Constructor for GetVertices service
    pub fn new(use_case: U, presenter: P) -> Self {
        Self {
            use_case,
            presenter,
        }
    }

    /// Execute use case and get output
    pub fn get_vertex_indices(&mut self) -> Result<GetVertexIndicesOutput, PresenterError> {
        self.use_case.execute(&mut self.presenter);

        self.presenter.get_output()
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/services/vertex/get_vertex_indices_service_test.rs"]
pub mod tests;
