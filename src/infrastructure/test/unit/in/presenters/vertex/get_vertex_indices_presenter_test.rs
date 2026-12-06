use super::*;

#[test]
fn new_get_vertex_indices_presenter_test() {
    // Act
    let presenter = GetVertexIndicesPresenter::new();

    // Assert
    assert_eq!(presenter, GetVertexIndicesPresenter { output: None })
}

#[test]
fn present_test() {
    // Arrange
    let mut presenter = GetVertexIndicesPresenter::new();
    let dto = GetVertexIndicesDto { indices: vec![] };
    let expected = Some(GetVertexIndicesOutput { value: vec![] });

    // Act
    presenter.present(dto);

    // Assert
    assert_eq!(presenter.output, expected)
}

#[test]
fn present_diversity_test() {
    // Arrange

    let indices = [1, 2, 3, 2, 3, 4];
    let mut presenter = GetVertexIndicesPresenter::new();
    let dto = GetVertexIndicesDto {
        indices: indices.to_vec(),
    };
    let expected = Some(GetVertexIndicesOutput {
        value: indices.to_vec(),
    });

    // Act
    presenter.present(dto);

    // Assert
    assert_eq!(presenter.output, expected)
}

#[test]
fn get_output_test() {
    // Arrange
    let mut presenter = GetVertexIndicesPresenter::new();
    let dto = GetVertexIndicesDto { indices: vec![] };
    presenter.present(dto);
    let expected = GetVertexIndicesOutput { value: vec![] };

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), expected);
}

#[test]
fn get_output_diversity_test() {
    // Arrange
    let indices = [1, 2, 3];

    let dto = GetVertexIndicesDto {
        indices: indices.to_vec(),
    };
    let mut presenter = GetVertexIndicesPresenter::new();
    let expected = GetVertexIndicesOutput {
        value: indices.to_vec(),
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
    let presenter = GetVertexIndicesPresenter::new();
    let expected = PresenterError::OutputNotInitializedError;

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), expected);
}
