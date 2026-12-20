use super::*;

#[test]
fn new_vertex_test() {
    // Arrange
    let position = Position {
        x: 1.0,
        y: 1.0,
        z: 5.0,
    };
    let color = Color {
        r: 1.0,
        g: 1.0,
        b: 0.0,
    };
    let texture_coordinates = TextureCoordinates { u: 1.0, v: 1.0 };

    // Act
    let vertex = Vertex::new(
        position.clone(),
        Some(color.clone()),
        Some(texture_coordinates.clone()),
    );

    // Assert
    assert_eq!(
        vertex,
        Vertex {
            position,
            color,
            texture_coordinates
        }
    );
}

#[test]
fn new_vertex_diversity_test() {
    // Arrange
    let position = Position {
        x: 45.0,
        y: 1.165,
        z: 0.0,
    };
    let color = Color {
        r: 0.1,
        g: 0.2,
        b: 1.0,
    };
    let texture_coordinates = TextureCoordinates { u: 47.0, v: 2.445 };

    // Act
    let vertex = Vertex::new(
        position.clone(),
        Some(color.clone()),
        Some(texture_coordinates.clone()),
    );

    // Assert
    assert_eq!(
        vertex,
        Vertex {
            position,
            color,
            texture_coordinates
        }
    );
}

#[test]
fn new_vertex_with_no_color_and_no_texture_test() {
    // Arrange
    let position = Position {
        x: 45.0,
        y: 1.165,
        z: 0.0,
    };

    // Act
    let vertex = Vertex::new(position.clone(), None, None);

    // Assert
    assert_eq!(
        vertex,
        Vertex {
            position,
            color: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0
            },
            texture_coordinates: TextureCoordinates { u: 0.0, v: 0.0 }
        }
    );
}

#[test]
fn get_position_test() {
    // Arrange
    let position = Position {
        x: 2.0,
        y: 0.0,
        z: 1.0,
    };
    let color = Color {
        r: 0.0,
        g: 0.2,
        b: 1.0,
    };
    let texture_coordinates = TextureCoordinates { u: 1.7, v: 7.7 };

    let vertex = Vertex::new(
        position.clone(),
        Some(color.clone()),
        Some(texture_coordinates),
    );

    // Act
    let result = vertex.get_position();

    // Assert
    assert_eq!(result, &position);
}

#[test]
fn get_color_test() {
    // Arrange
    let position = Position {
        x: 2.0,
        y: 0.0,
        z: 1.0,
    };
    let color = Color {
        r: 0.0,
        g: 0.2,
        b: 1.0,
    };

    let vertex = Vertex::new(position, Some(color.clone()), None);

    // Act
    let result = vertex.get_color();

    // Assert
    assert_eq!(result, &color);
}

#[test]
fn set_position_test() {
    // Arrange
    let position = Position {
        x: 2.0,
        y: 0.0,
        z: 1.0,
    };
    let position_target = Position {
        x: f32::MAX,
        y: 0.0,
        z: 1.0,
    };
    let color = Color {
        r: 0.0,
        g: 0.2,
        b: 1.0,
    };

    let mut vertex = Vertex::new(position, Some(color), None);

    // Act
    vertex.set_position(position_target.clone());

    // Assert
    assert_eq!(vertex.get_position(), &position_target);
}

#[test]
fn set_color_test() {
    // Arrange
    let position = Position {
        x: 2.0,
        y: 0.0,
        z: 1.0,
    };
    let color = Color {
        r: 0.0,
        g: 0.2,
        b: 1.0,
    };
    let color_target = Color {
        r: f32::MAX,
        g: 0.9,
        b: 0.1,
    };
    let texture_coordinates = TextureCoordinates { u: 0.4, v: 1.0 };

    let mut vertex = Vertex::new(position, Some(color), Some(texture_coordinates));

    // Act
    vertex.set_color(color_target.clone());

    // Assert
    assert_eq!(vertex.get_color(), &color_target);
}
