use crate::interfaces::r#in::presenter_core::MockPresenter;

use super::*;

#[test]
fn get_vertices_test() {
    // Arrange
    let mut presenter = MockPresenter::new();
    let use_case = GetVerticesUseCase;

    // Expect
    presenter.expect_present().once().times(1).returning(|_| ());

    // Act
    use_case.execute(&mut presenter);
}
