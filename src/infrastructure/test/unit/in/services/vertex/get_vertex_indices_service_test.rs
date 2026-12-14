use std::{cell::RefCell, rc::Rc};

use super::*;
use application::interfaces::r#in::presenter_core::Presenter as PresenterCore;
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
    let repository = Rc::new(RefCell::new(VertexHeapRepository::new()));
    let use_case = GetVertexIndicesUseCase::new(repository);
    let presenter = GetVertexIndicesPresenter::new();

    // Act
    let vertex_service = GetVertexIndicesServiceTemplate::new(use_case.clone(), presenter.clone());

    // Assert
    assert_eq!(
        vertex_service,
        GetVertexIndicesServiceTemplate {
            use_case,
            presenter,
        }
    )
}

#[test]
fn get_vertex_indices_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(VertexHeapRepository::new()));
    let use_case = GetVertexIndicesUseCase::new(repository);
    let presenter = GetVertexIndicesPresenter::new();
    let mut vertex_service = GetVertexIndicesServiceTemplate::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertex_indices();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn get_vertex_indices_failure_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(VertexHeapRepository::new()));
    let use_case = GetVertexIndicesUseCase::new(repository);
    let mut presenter = MockGetVertexIndicesPresenter::new();

    // Expect
    presenter
        .expect_get_output()
        .once()
        .returning(|| Err(PresenterError::OutputNotInitializedError));
    presenter.expect_present().once().returning(|_| ());

    // Arrange 2
    let mut vertex_service = GetVertexIndicesServiceTemplate::new(use_case.clone(), presenter);

    // Act
    let result = vertex_service.get_vertex_indices();

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        PresenterError::OutputNotInitializedError
    );
}
