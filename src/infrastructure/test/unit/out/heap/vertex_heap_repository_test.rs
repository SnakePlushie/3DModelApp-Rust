use super::*;

fn initial_vertices() -> Vec<Vertex> {
    [
        Vertex::new(
            Position {
                x: -0.0868241,
                y: 0.49240386,
                z: 0.0,
            },
            Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            },
        ),
        Vertex::new(
            Position {
                x: -0.49513406,
                y: 0.06958647,
                z: 0.0,
            },
            Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            },
        ),
        Vertex::new(
            Position {
                x: -0.21918549,
                y: -0.44939706,
                z: 0.0,
            },
            Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            },
        ),
        Vertex::new(
            Position {
                x: 0.35966998,
                y: -0.3473291,
                z: 0.0,
            },
            Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
            },
        ),
        Vertex::new(
            Position {
                x: 0.44147372,
                y: 0.2347359,
                z: 0.0,
            },
            Color {
                r: 0.5,
                g: 0.0,
                b: 0.5,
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
