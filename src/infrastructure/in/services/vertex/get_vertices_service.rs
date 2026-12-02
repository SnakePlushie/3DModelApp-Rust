use application::{
    interfaces::r#in::vertex::get_vertices_interface::GetVerticesInterface,
    use_cases::vertex::get_vertices::GetVerticesUseCase,
};

use crate::r#in::{
    output::vertex::get_vertices_output::GetVerticesOutput,
    presenters::{presenter::Presenter, vertex::get_vertices_presenter::GetVerticesPresenter},
};

#[derive(Clone)]
pub struct GetVerticesService {
    use_case: GetVerticesUseCase,
    presenter: GetVerticesPresenter,
}

impl GetVerticesService {
    pub fn new(use_case: GetVerticesUseCase, presenter: GetVerticesPresenter) -> Self {
        Self {
            use_case,
            presenter,
        }
    }

    pub fn get_vertices(&mut self) -> GetVerticesOutput {
        self.use_case.execute(&mut self.presenter);

        self.presenter.get_output().unwrap() // Panic on purpose
    }
}
