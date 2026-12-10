use mockall::predicate;

use super::*;
use crate::interfaces::r#in::presenter_core::MockPresenter;
use crate::interfaces::out::vertex_repository::MockVertexRepository;

#[test]
fn get_vertices_test() {
    // Arrange
    let mut presenter = MockPresenter::new();
    let mut repository = MockVertexRepository::new();

    // Expect
    presenter
        .expect_present()
        .once()
        .with(predicate::eq(GetVerticesDto { vertices: vec![] }))
        .returning(|_| ());
    repository.expect_get_vertices().once().returning(|| vec![]);

    // Arrange 2
    let use_case = GetVerticesUseCase::new(&repository);

    // Act
    use_case.execute(&mut presenter);
}
