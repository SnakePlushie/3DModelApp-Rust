use application::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::r#in::vertex::get_vertices_interface::GetVerticesInterface,
};

use crate::r#in::{
    output::vertex::get_vertices_output::GetVerticesOutput,
    presenters::{errors::presenter_error::PresenterError, presenter::Presenter},
};

#[derive(Debug, PartialEq)]
pub struct GetVerticesService<'u, U, P> {
    use_case: &'u U,
    presenter: P,
}

impl<'u, U, P> GetVerticesService<'u, U, P>
where
    U: GetVerticesInterface,
    P: Presenter<GetVerticesDto, GetVerticesOutput>,
{
    /// Constructor for GetVertices service
    pub fn new(use_case: &'u U, presenter: P) -> Self {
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

impl<'u, U, P> Clone for GetVerticesService<'u, U, P>
where
    P: Presenter<GetVerticesDto, GetVerticesOutput> + Clone,
{
    fn clone(&self) -> Self {
        GetVerticesService {
            use_case: self.use_case,
            presenter: self.presenter.clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/services/vertex/get_vertices_service_test.rs"]
pub mod tests;
