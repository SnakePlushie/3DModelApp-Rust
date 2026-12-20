use domain::value_objects::{
    color::Color, position::Position, texture_coordinates::TextureCoordinates,
};

use super::*;

#[test]
fn to_vertex_output_test() {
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
    let texture_id = 9;
    let texture_coordinates = TextureCoordinates { u: 0.1, v: 0.004 };
    let vertex = Vertex::new(
        position,
        Some(color),
        Some(texture_id),
        Some(texture_coordinates),
    );

    // Act
    let vertex_ouput = VertexOutput::from(vertex);

    // Assert
    assert_eq!(
        vertex_ouput,
        VertexOutput {
            position: [1.0, 3.4, 0.001],
            color: [0.1, 0.004, 1.0],
            texture_id: 9,
            texture_coordinates: [0.1, 0.004],
        }
    )
}

#[test]
fn to_vertex_output_diversity_test() {
    // Arrange
    let position = Position {
        x: f32::MAX,
        y: 1.0,
        z: f32::MIN,
    };
    let vertex = Vertex::new(position, None, None, None);

    // Act
    let vertex_ouput = VertexOutput::from(vertex);

    // Assert
    assert_eq!(
        vertex_ouput,
        VertexOutput {
            position: [f32::MAX, 1.0, f32::MIN],
            color: [0.0, 0.0, 0.0],
            texture_id: 0,
            texture_coordinates: [0.0, 0.0],
        }
    )
}
