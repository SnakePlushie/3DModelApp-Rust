use crate::r#in::{
    output::vertex::get_vertex_indices_output::GetVertexIndicesOutput,
    presenters::{errors::presenter_error::PresenterError, presenter::Presenter},
};
use application::{
    dto::vertex::get_vertex_indices_dto::GetVertexIndicesDto,
    interfaces::r#in::presenter_core::Presenter as PresenterCore,
};

#[derive(Clone, Debug, PartialEq)]
pub struct GetVertexIndicesPresenter {
    output: Option<GetVertexIndicesOutput>,
}

impl GetVertexIndicesPresenter {
    pub fn new() -> Self {
        Self { output: None }
    }
}

impl PresenterCore<GetVertexIndicesDto> for GetVertexIndicesPresenter {
    fn present(&mut self, dto: GetVertexIndicesDto) {
        self.output = Some(GetVertexIndicesOutput { value: dto.indices });
    }
}

impl Presenter<GetVertexIndicesDto, GetVertexIndicesOutput> for GetVertexIndicesPresenter {
    fn get_output(&self) -> Result<GetVertexIndicesOutput, PresenterError> {
        self.output
            .clone()
            .ok_or(PresenterError::OutputNotInitializedError)
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/presenters/vertex/get_vertex_indices_presenter_test.rs"]
pub mod tests;
