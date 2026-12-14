use std::{cell::RefCell, rc::Rc};

use super::*;
use application::interfaces::r#in::presenter_core::Presenter as PresenterCore;
use mockall::mock;

// Need to mock the presenter to chooose the if the result is Ok or Err
mock! {
    GetVerticesPresenter<GetVerticesDto> {}

    impl PresenterCore<GetVerticesDto> for GetVerticesPresenter<GetVerticesDto> {
        fn present(&mut self, dto: GetVerticesDto);
    }
    impl Presenter<GetVerticesDto, GetVerticesOutput> for GetVerticesPresenter<GetVerticesDto> {
        fn get_output(&self) -> Result<GetVerticesOutput, PresenterError>;
    }
}

#[test]
fn new_vertex_service_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(VertexHeapRepository::new()));
    let use_case = GetVerticesUseCase::new(repository);
    let presenter = GetVerticesPresenter::new();

    // Act
    let vertex_service = GetVerticesServiceTemplate::new(use_case.clone(), presenter.clone());

    // Assert
    assert_eq!(
        vertex_service,
        GetVerticesServiceTemplate {
            use_case,
            presenter,
        }
    )
}

#[test]
fn get_vertices_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(VertexHeapRepository::new()));
    let use_case = GetVerticesUseCase::new(repository);
    let presenter = GetVerticesPresenter::new();
    let mut vertex_service = GetVerticesServiceTemplate::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertices();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn get_vertices_failure_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(VertexHeapRepository::new()));
    let use_case = GetVerticesUseCase::new(repository);
    let mut presenter = MockGetVerticesPresenter::new();

    // Expect
    presenter
        .expect_get_output()
        .once()
        .returning(|| Err(PresenterError::OutputNotInitializedError));
    presenter.expect_present().once().returning(|_| ());

    // Arrange 2
    let mut vertex_service = GetVerticesServiceTemplate::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertices();

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        PresenterError::OutputNotInitializedError
    );
}
