use std::{cell::RefCell, rc::Rc};

use super::*;
use application::interfaces::r#in::presenter_core::Presenter as PresenterCore;
use mockall::mock;

// Need to mock the presenter to choose the if the result is Ok or Err
mock! {
    GetTexturesPresenter<GetTexturesDto> {}

    impl PresenterCore<GetTexturesDto> for GetTexturesPresenter<GetTexturesDto> {
        fn present(&mut self, dto: GetTexturesDto);
    }
    impl Presenter<GetTexturesDto, GetTexturesOutput> for GetTexturesPresenter<GetTexturesDto> {
        fn get_output(&self) -> Result<GetTexturesOutput, PresenterError>;
    }
}

#[test]
fn new_texture_service_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(TextureHeapRepository::new()));
    let use_case = GetTexturesUseCase::new(repository);
    let presenter = GetTexturesPresenter::new();

    // Act
    let texture_service = GetTexturesServiceTemplate::new(use_case.clone(), presenter.clone());

    // Assert
    assert_eq!(
        texture_service,
        GetTexturesServiceTemplate {
            use_case,
            presenter,
        }
    )
}

#[test]
fn get_textures_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(TextureHeapRepository::new()));
    let use_case = GetTexturesUseCase::new(repository);
    let presenter = GetTexturesPresenter::new();
    let mut texture_service = GetTexturesServiceTemplate::new(use_case, presenter);

    // Act
    let result = texture_service.get_textures();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn get_textures_failure_test() {
    // Arrange
    let repository = Rc::new(RefCell::new(TextureHeapRepository::new()));
    let use_case = GetTexturesUseCase::new(repository);
    let mut presenter = MockGetTexturesPresenter::new();

    // Expect
    presenter
        .expect_get_output()
        .once()
        .returning(|| Err(PresenterError::OutputNotInitializedError));
    presenter.expect_present().once().returning(|_| ());

    // Arrange 2
    let mut texture_service = GetTexturesServiceTemplate::new(use_case, presenter);

    // Act
    let result = texture_service.get_textures();

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        PresenterError::OutputNotInitializedError
    );
}
