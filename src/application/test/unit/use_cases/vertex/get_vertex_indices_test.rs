use mockall::predicate;

use super::*;
use crate::interfaces::r#in::presenter_core::MockPresenter;
use crate::interfaces::out::vertex_repository::MockVertexRepository;

#[test]
fn get_vertex_indices_test() {
    // Arrange
    let mut presenter = MockPresenter::new();
    let mut repository = MockVertexRepository::new();

    // Expect
    presenter
        .expect_present()
        .once()
        .with(predicate::eq(GetVertexIndicesDto { indices: vec![] }))
        .returning(|_| ());
    repository
        .expect_get_vertex_indices()
        .once()
        .returning(|| vec![]);

    // Arrange 2
    let use_case = GetVertexIndicesUseCase::new(repository);

    // Act
    use_case.execute(&mut presenter);
}
