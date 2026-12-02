use super::*;
use application::{
    dto::vertex::get_vertices_dto::GetVerticesDto,
    interfaces::r#in::presenter_core::Presenter as PresenterCore,
};
use mockall::mock;

mock! {
    #[derive(Debug, PartialEq)]
    GetVerticesPresenter<GetVerticesDto> {}

    impl PartialEq for GetVerticesPresenter<GetVerticesDto> {
        fn eq(&self, other: &Self) -> bool {
            self.output == other.output
        }
    }

    impl PresenterCore<GetVerticesDto> for GetVerticesPresenter<GetVerticesDto> {
        fn present(&mut self, dto: GetVerticesDto);
    }
    impl Presenter<GetVerticesDto, GetVerticesOutput> for GetVerticesPresenter<GetVerticesDto> {
        fn get_output(&self) -> Result<GetVerticesOutput, PresenterError>;
    }
}

mock! {
    #[derive(Debug, PartialEq)]
    GetVerticesUseCase {}

    impl GetVerticesInterface for GetVerticesUseCase {
        #[mockall::concretize]
        fn execute<T: PresenterCore<GetVerticesDto>>(&self, presenter: &mut T);
    }

        impl PartialEq for GetVerticesUseCase {
        fn eq(&self, other: &Self) -> bool {
            return true;
        }
    }
}

#[test]
fn new_vertex_service_test() {
    // Arrange
    let mut use_case = MockGetVerticesUseCase::new();
    let mut presenter = MockGetVerticesPresenter::new();

    // Expect
    use_case.expect_eq().once().returning(|_| true);
    presenter.expect_eq().once().returning(|_| true);

    // Act
    let vertex_service = GetVerticesService::new(use_case, presenter);

    // Assert
    assert_eq!(
        vertex_service,
        GetVerticesService {
            use_case: MockGetVerticesUseCase::new(),
            presenter: MockGetVerticesPresenter::new(),
        }
    )
}

#[test]
fn get_vertices_test() {
    // Arrange
    let mut presenter = MockGetVerticesPresenter::new();
    let mut use_case = MockGetVerticesUseCase::new();

    // Except
    presenter
        .expect_get_output()
        .once()
        .times(1)
        .returning(|| Ok(GetVerticesOutput { value: vec![] }));
    use_case.expect_execute().once().returning(|_| ());

    // Arrange 2
    let mut vertex_service = GetVerticesService::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertices();

    // Assert
    assert!(result.is_ok());
}

#[test]
fn get_vertices_failure_test() {
    // Arrange
    let mut presenter = MockGetVerticesPresenter::new();
    let mut use_case = MockGetVerticesUseCase::new();

    // Expect
    presenter
        .expect_get_output()
        .once()
        .times(1)
        .returning(|| Err(PresenterError::OutputNotInitializedError));
    use_case.expect_execute().once().returning(|_| ());

    // Arrange 2
    let mut vertex_service = GetVerticesService::new(use_case, presenter);

    // Act
    let result = vertex_service.get_vertices();

    // Assert
    assert!(result.is_err());
    assert_eq!(
        result.unwrap_err(),
        PresenterError::OutputNotInitializedError
    );
}
