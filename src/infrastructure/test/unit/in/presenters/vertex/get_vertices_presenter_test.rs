use domain::{
    entities::vertex::Vertex,
    value_objects::{color::Color, position::Position, texture_coordinates::TextureCoordinates},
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
    let color = Color {
        r: 0.1,
        g: 0.004,
        b: 1.0,
    };
    let position2 = Position {
        x: f32::MAX,
        y: 1.0,
        z: f32::MIN,
    };
    let texture_id = 1;
    let texture_coordinates = TextureCoordinates { u: 0.8, v: 0.1 };
    let vertex1 = Vertex::new(position1, Some(color), Some(texture_id), None);
    let vertex2 = Vertex::new(position2, None, None, Some(texture_coordinates));
    let mut presenter = GetVerticesPresenter::new();
    let dto = GetVerticesDto {
        vertices: vec![vertex1, vertex2],
    };
    let expected = Some(GetVerticesOutput {
        value: vec![
            VertexOutput {
                position: [1.0, 3.4, 0.001],
                color: [0.1, 0.004, 1.0],
                texture_id: 1,
                texture_coordinates: [0.0, 0.0],
            },
            VertexOutput {
                position: [f32::MAX, 1.0, f32::MIN],
                color: [0.0, 0.0, 0.0],
                texture_id: 0,
                texture_coordinates: [0.8, 0.1],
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
    let texture_coordinates = TextureCoordinates { u: 24.0, v: 0.001 };
    let vertex = Vertex::new(position, Some(color), None, Some(texture_coordinates));

    let dto = GetVerticesDto {
        vertices: vec![vertex],
    };
    let mut presenter = GetVerticesPresenter::new();
    let expected = GetVerticesOutput {
        value: vec![VertexOutput {
            position: [1.0, 3.4, 0.001],
            color: [0.1, 0.004, 1.0],
            texture_id: 0,
            texture_coordinates: [24.0, 0.001],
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
