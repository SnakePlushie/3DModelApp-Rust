use domain::entities::texture::Texture;

use super::*;

#[test]
fn new_get_textures_presenter_test() {
    // Act
    let presenter = GetTexturesPresenter::new();

    // Assert
    assert_eq!(presenter, GetTexturesPresenter { output: None })
}

#[test]
fn present_test() {
    // Arrange
    let mut presenter = GetTexturesPresenter::new();
    let dto = GetTexturesDto { textures: vec![] };
    let expected = Some(GetTexturesOutput { value: vec![] });

    // Act
    presenter.present(dto);

    // Assert
    assert_eq!(presenter.output, expected)
}

#[test]
fn present_diversity_test() {
    // Arrange
    let id1 = 1;
    let path = String::from("test");
    let id2 = 21;
    let texture1 = Texture::new(id1, path.clone());
    let texture2 = Texture::new(id2, path.clone());
    let mut presenter = GetTexturesPresenter::new();
    let dto = GetTexturesDto {
        textures: vec![texture1, texture2],
    };
    let expected = Some(GetTexturesOutput {
        value: vec![
            TextureOutput {
                id: id1,
                path: path.clone(),
            },
            TextureOutput { id: id2, path },
        ],
    });

    // Act
    presenter.present(dto);

    // Assert
    assert_eq!(presenter.output, expected)
}

#[test]
fn get_output_test() {
    // Arrange
    let mut presenter = GetTexturesPresenter::new();
    let dto = GetTexturesDto { textures: vec![] };
    presenter.present(dto);
    let expected = GetTexturesOutput { value: vec![] };

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), expected);
}

#[test]
fn get_output_diversity_test() {
    // Arrange
    let id = 2;
    let path = String::from("test");
    let texture = Texture::new(id, path.clone());

    let dto = GetTexturesDto {
        textures: vec![texture],
    };
    let mut presenter = GetTexturesPresenter::new();
    let expected = GetTexturesOutput {
        value: vec![TextureOutput { id, path }],
    };
    presenter.present(dto);

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), expected)
}

#[test]
fn get_output_failure_test() {
    // Arrange
    let presenter = GetTexturesPresenter::new();
    let expected = PresenterError::OutputNotInitializedError;

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), expected);
}
