use super::*;

fn initial_vertices() -> Vec<Vertex> {
    [
        Vertex::new(
            Position {
                x: 0.0,
                y: 0.5,
                z: 0.0,
            },
            Color {
                r: 1.0,
                g: 0.0,
                b: 0.0,
            },
        ),
        Vertex::new(
            Position {
                x: -0.5,
                y: -0.5,
                z: 0.0,
            },
            Color {
                r: 0.0,
                g: 1.0,
                b: 0.0,
            },
        ),
        Vertex::new(
            Position {
                x: 0.5,
                y: -0.5,
                z: 0.0,
            },
            Color {
                r: 0.0,
                g: 0.0,
                b: 1.0,
            },
        ),
    ]
    .to_vec()
}

fn initial_indices() -> Vec<u16> {
    [0, 1, 4, 1, 2, 4, 2, 3, 4].to_vec()
}

#[test]
fn new_vertex_repository_test() {
    // Act
    let vertex_repository = VertexHeapRepository::new();

    // Assert
    assert_eq!(
        vertex_repository,
        VertexHeapRepository {
            vertices: initial_vertices(),
            indices: initial_indices(),
        }
    );
}

#[test]
fn get_vertices_test() {
    // Arrange
    let vertex_repository = VertexHeapRepository::new();

    // Act
    let vertices = vertex_repository.get_vertices();

    // Assert
    assert_eq!(vertices, initial_vertices());
}

#[test]
fn get_vertex_indices_test() {
    // Arrange
    let vertex_repository = VertexHeapRepository::new();

    // Act
    let vertex_indices = vertex_repository.get_vertex_indices();

    // Assert
    assert_eq!(vertex_indices, initial_indices());
}
