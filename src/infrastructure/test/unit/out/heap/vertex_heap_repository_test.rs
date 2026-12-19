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

#[test]
fn add_vertex_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let mut expected = initial_vertices();
    let new_vertex = Vertex::new(
        Position {
            x: 0.1,
            y: 8.2347359,
            z: 1.0,
        },
        Color {
            r: 0.2,
            g: 0.1,
            b: 0.1,
        },
    );
    expected.push(new_vertex.clone());
    // Act
    vertex_repository.add_vertex(new_vertex);

    // Assert
    assert_eq!(vertex_repository.get_vertices(), expected);
}

#[test]
fn add_vertex_diversity_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let mut expected = initial_vertices();
    let new_vertex = Vertex::new(
        Position {
            x: 0.8,
            y: 8.9,
            z: 1.1,
        },
        Color {
            r: 0.3,
            g: 0.3,
            b: 0.64,
        },
    );
    expected.push(new_vertex.clone());
    // Act
    vertex_repository.add_vertex(new_vertex);

    // Assert
    assert_eq!(vertex_repository.get_vertices(), expected);
}
