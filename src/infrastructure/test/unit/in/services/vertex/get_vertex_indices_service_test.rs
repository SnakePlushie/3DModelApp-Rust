use crate::{
    r#in::presenters::vertex::get_vertex_indices_presenter::GetVertexIndicesPresenter,
    out::heap::vertex_heap_repository::VertexHeapRepository,
};

use super::*;
use application::{
    dto::vertex::get_vertex_indices_dto::GetVertexIndicesDto,
    interfaces::r#in::presenter_core::Presenter as PresenterCore,
    use_cases::vertex::get_vertex_index::GetVertexIndicesUseCase,
};
use mockall::mock;

// Need to mock the presenter to chooose the if the result is Ok or Err
mock! {
    GetVertexIndicesPresenter<GetVertexIndicesDto> {}

    impl PresenterCore<GetVertexIndicesDto> for GetVertexIndicesPresenter<GetVertexIndicesDto> {
        fn present(&mut self, dto: GetVertexIndicesDto);
    }
    impl Presenter<GetVertexIndicesDto, GetVertexIndicesOutput> for GetVertexIndicesPresenter<GetVertexIndicesDto> {
        fn get_output(&self) -> Result<GetVertexIndicesOutput, PresenterError>;
    }
}

#[test]
fn new_vertex_service_test() {
    // Arrange
    let use_case = GetVertexIndicesUseCase::new(VertexHeapRepository::new());
    let presenter = GetVertexIndicesPresenter::new();

    // Act
    let vertex_service = GetVertexIndicesServiceTemplate::new(use_case, presenter);

    // Assert
    assert_eq!(
        vertex_service,
        GetVertexIndicesServiceTemplate {
            use_case: GetVertexIndicesUseCase::new(VertexHeapRepository::new()),
            presenter: GetVertexIndicesPresenter::new(),
        }
    )
}

#[test]
fn get_vertex_indices_test() {
    // Arrange
    let presenter = GetVertexIndicesPresenter::new();
    let use_case = GetVertexIndicesUseCase::new(VertexHeapRepository::new());
    let mut vertex_service = GetVertexIndicesServiceTemplate::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertex_indices();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn get_vertex_indices_failure_test() {
    // Arrange
    let mut presenter = MockGetVertexIndicesPresenter::new();
    let use_case = GetVertexIndicesUseCase::new(VertexHeapRepository::new());

    // Expect
    presenter
        .expect_get_output()
        .once()
        .returning(|| Err(PresenterError::OutputNotInitializedError));
    presenter.expect_present().once().returning(|_| ());

    // Arrange 2
    let mut vertex_service = GetVertexIndicesServiceTemplate::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertex_indices();

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        PresenterError::OutputNotInitializedError
    );
}
