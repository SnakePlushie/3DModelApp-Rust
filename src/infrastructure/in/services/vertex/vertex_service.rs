use application::{
    interfaces::r#in::vertex::get_vertices_interface::GetVerticesInterface,
    use_cases::vertex::get_vertices::GetVerticesUseCase,
};

use crate::r#in::{
    output::vertex::get_vertices_output::GetVerticesOutput,
    presenters::{presenter::Presenter, vertex::get_vertices_presenter::GetVerticesPresenter},
};

#[derive(Clone)]
pub struct VertexService {
    get_vertices_use_case: GetVerticesUseCase,
    get_vertices_presenter: GetVerticesPresenter,
}

impl VertexService {
    pub fn new(
        get_vertices_use_case: GetVerticesUseCase,
        get_vertices_presenter: GetVerticesPresenter,
    ) -> Self {
        Self {
            get_vertices_use_case,
            get_vertices_presenter,
        }
    }

    pub fn get_vertices(&mut self) -> GetVerticesOutput {
        self.get_vertices_use_case
            .execute(&mut self.get_vertices_presenter);

        self.get_vertices_presenter.get_output().unwrap() // Panic on purpose
    }
}
