use super::*;

#[test]
fn new_texture_test() {
    // Arrange
    let id = 1;
    let path = String::from("test");

    // Act
    let texture = Texture::new(id.clone(), path.clone());

    // Assert
    assert_eq!(texture, Texture { id, path });
}

#[test]
fn new_texture_diversity_test() {
    // Arrange
    let id = 9;
    let path = String::from("test2");

    // Act
    let texture = Texture::new(id.clone(), path.clone());

    // Assert
    assert_eq!(texture, Texture { id, path });
}

#[test]
fn get_id_test() {
    // Arrange
    let id = 2;
    let path = String::from("test");

    let texture = Texture::new(id, path);

    // Act
    let result = texture.get_id();

    // Assert
    assert_eq!(result, &id);
}

#[test]
fn get_id_diversity_test() {
    // Arrange
    let id = 1;
    let path = String::from("test");

    let texture = Texture::new(id, path);

    // Act
    let result = texture.get_id();

    // Assert
    assert_eq!(result, &id);
}

#[test]
fn get_path_test() {
    // Arrange
    let id = 1;
    let path = String::from("test");

    let texture = Texture::new(id, path.clone());

    // Act
    let result = texture.get_path();

    // Assert
    assert_eq!(result, &path);
}

#[test]
fn get_path_diversity_test() {
    // Arrange
    let id = 1;
    let path = String::from("test2");

    let texture = Texture::new(id, path.clone());

    // Act
    let result = texture.get_path();

    // Assert
    assert_eq!(result, &path);
}
