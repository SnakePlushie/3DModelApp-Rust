use domain::{
    entities::vertex::Vertex,
    value_objects::{color::Color, position::Position},
};

use super::*;

#[test]
fn new_get_vertices_presenter_test() {
    // Act
    let presenter = GetVerticesPresenter::new();

    // Assert
    assert_eq!(presenter, GetVerticesPresenter { output: None })
}

#[test]
fn present_test() {
    // Arrange
    let mut presenter = GetVerticesPresenter::new();
    let dto = GetVerticesDto { vertices: vec![] };
    let expected = Some(GetVerticesOutput { value: vec![] });

    // Act
    presenter.present(dto);

    // Assert
    assert_eq!(presenter.output, expected)
}

#[test]
fn present_diversity_test() {
    // Arrange
    let position1 = Position {
        x: 1.0,
        y: 3.4,
        z: 0.001,
    };
    let color1 = Color {
        r: 0.1,
        g: 0.004,
        b: 1.0,
    };
    let position2 = Position {
        x: f32::MAX,
        y: 1.0,
        z: f32::MIN,
    };
    let color2 = Color {
        r: 0.8,
        g: 0.1,
        b: 0.7,
    };
    let vertex1 = Vertex::new(position1, color1);
    let vertex2 = Vertex::new(position2, color2);
    let mut presenter = GetVerticesPresenter::new();
    let dto = GetVerticesDto {
        vertices: vec![vertex1, vertex2],
    };
    let expected = Some(GetVerticesOutput {
        value: vec![
            VertexOutput {
                position: [1.0, 3.4, 0.001],
                color: [0.1, 0.004, 1.0],
            },
            VertexOutput {
                position: [f32::MAX, 1.0, f32::MIN],
                color: [0.8, 0.1, 0.7],
            },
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
    let mut presenter = GetVerticesPresenter::new();
    let dto = GetVerticesDto { vertices: vec![] };
    presenter.present(dto);
    let expected = GetVerticesOutput { value: vec![] };

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), expected);
}

#[test]
fn get_output_diversity_test() {
    // Arrange
    let position = Position {
        x: 1.0,
        y: 3.4,
        z: 0.001,
    };
    let color = Color {
        r: 0.1,
        g: 0.004,
        b: 1.0,
    };
    let vertex = Vertex::new(position, color);

    let dto = GetVerticesDto {
        vertices: vec![vertex],
    };
    let mut presenter = GetVerticesPresenter::new();
    let expected = GetVerticesOutput {
        value: vec![VertexOutput {
            position: [1.0, 3.4, 0.001],
            color: [0.1, 0.004, 1.0],
        }],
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
    let presenter = GetVerticesPresenter::new();
    let expected = PresenterError::OutputNotInitializedError;

    // Act
    let result = presenter.get_output();

    // Assert
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), expected);
}
