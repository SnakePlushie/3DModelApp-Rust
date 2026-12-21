use super::*;

#[test]
fn new_texture_repository_test() {
    // Act
    let texture_repository = TextureHeapRepository::new();

    // Assert
    assert_eq!(
        texture_repository,
        TextureHeapRepository { textures: vec![] }
    );
}

#[test]
fn get_textures_test() {
    // Arrange
    let texture_repository = TextureHeapRepository::new();

    // Act
    let textures = texture_repository.get_textures();

    // Assert
    assert_eq!(textures, vec![]);
}

#[test]
fn get_textures_diversity_test() {
    // Arrange
    let mut texture_repository: TextureHeapRepository = TextureHeapRepository::new();
    let texture = Texture::new(1, String::from("test"));
    texture_repository.create_texture(String::from("test"));

    // Act
    let textures = texture_repository.get_textures();

    // Assert
    assert_eq!(textures, vec![texture]);
}

#[test]
fn create_texture_test() {
    // Arrange
    let mut texture_repository = TextureHeapRepository::new();
    let mut expected = vec![];
    let path = String::from("test");
    let new_texture = Texture::new(1, path.clone());
    expected.push(new_texture);

    // Act
    texture_repository.create_texture(path);

    // Assert
    assert_eq!(texture_repository.get_textures(), expected);
}

#[test]
fn create_texture_diversity_test() {
    // Arrange
    let mut texture_repository = TextureHeapRepository::new();
    let mut expected = vec![];
    let path = String::from("new");
    let new_texture = Texture::new(1, path.clone());
    expected.push(new_texture.clone());

    // Act
    texture_repository.create_texture(path);

    // Assert
    assert_eq!(texture_repository.get_textures(), expected);
}
