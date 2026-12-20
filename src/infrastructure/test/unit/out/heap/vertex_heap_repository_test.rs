use domain::value_objects::{
    color::Color, position::Position, texture_coordinates::TextureCoordinates,
};

use super::*;

#[test]
fn new_vertex_repository_test() {
    // Act
    let vertex_repository = VertexHeapRepository::new();

    // Assert
    assert_eq!(
        vertex_repository,
        VertexHeapRepository {
            vertices: vec![],
            indices: vec![],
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
    assert_eq!(vertices, vec![]);
}

#[test]
fn get_vertices_diversty_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let vertex = Vertex::new(
        Position {
            x: 0.0,
            y: 23424.2347358,
            z: -1.0,
        },
        Some(Color {
            r: 0.27,
            g: 0.8,
            b: 0.02,
        }),
        None,
    );
    vertex_repository.add_vertex(vertex.clone());

    // Act
    let vertices = vertex_repository.get_vertices();

    // Assert
    assert_eq!(vertices, vec![vertex]);
}

#[test]
fn get_vertex_indices_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let indices = &[1, 2, 3];
    vertex_repository.add_vertex_indices(&mut indices.to_vec());

    // Act
    let vertex_indices = vertex_repository.get_vertex_indices();

    // Assert
    assert_eq!(vertex_indices, indices.to_vec());
}

#[test]
fn get_vertex_indices_diversity_test() {
    // Arrange
    let vertex_repository = VertexHeapRepository::new();

    // Act
    let vertex_indices = vertex_repository.get_vertex_indices();

    // Assert
    assert_eq!(vertex_indices, vec![]);
}

#[test]
fn add_vertex_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let mut expected = vec![];
    let new_vertex = Vertex::new(
        Position {
            x: 0.1,
            y: 8.2347359,
            z: 1.0,
        },
        None,
        Some(TextureCoordinates { u: 0.2, v: 0.1 }),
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
    let mut expected = vec![];
    let new_vertex = Vertex::new(
        Position {
            x: 0.8,
            y: 8.9,
            z: 1.1,
        },
        Some(Color {
            r: 0.3,
            g: 0.3,
            b: 0.64,
        }),
        Some(TextureCoordinates { u: 0.0, v: 4.2 }),
    );
    expected.push(new_vertex.clone());

    // Act
    vertex_repository.add_vertex(new_vertex);

    // Assert
    assert_eq!(vertex_repository.get_vertices(), expected);
}

#[test]
fn add_vertex_indices_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let mut expected = vec![];
    let new_indices = &[1, 2, 3];
    expected.append(&mut new_indices.to_vec());

    // Act
    vertex_repository.add_vertex_indices(&mut new_indices.to_vec());

    // Assert
    assert_eq!(vertex_repository.get_vertex_indices(), expected);
}

#[test]
fn add_vertex_indices_diversity_test() {
    // Arrange
    let mut vertex_repository = VertexHeapRepository::new();
    let mut expected = vec![];
    let new_indices = &[4, 5, 6];
    expected.append(&mut new_indices.to_vec());

    // Act
    vertex_repository.add_vertex_indices(&mut new_indices.to_vec());

    // Assert
    assert_eq!(vertex_repository.get_vertex_indices(), expected);
}
