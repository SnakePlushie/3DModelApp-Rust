use mockall::predicate;

use super::*;
use crate::interfaces::r#in::presenter_core::MockPresenter;
use crate::interfaces::out::texture_repository::MockTextureRepository;

#[test]
fn get_textures_test() {
    // Arrange
    let mut presenter = MockPresenter::new();
    let repository = Rc::new(RefCell::new(MockTextureRepository::new()));

    // Expect
    presenter
        .expect_present()
        .once()
        .with(predicate::eq(GetTexturesDto { textures: vec![] }))
        .returning(|_| ());
    repository
        .borrow_mut()
        .expect_get_textures()
        .once()
        .returning(|| vec![]);

    // Arrange 2
    let use_case = GetTexturesUseCase::new(repository);

    // Act
    use_case.execute(&mut presenter);
}
