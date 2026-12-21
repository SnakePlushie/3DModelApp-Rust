use super::*;

#[test]
fn to_texture_output_test() {
    // Arrange
    let id = 1;
    let path = String::from("test");
    let texture = Texture::new(id, path.clone());

    // Act
    let texture_ouput = TextureOutput::from(texture);

    // Assert
    assert_eq!(texture_ouput, TextureOutput { id, path })
}

#[test]
fn to_texture_output_diversity_test() {
    // Arrange
    let id = 4;
    let path = String::from("new");
    let texture = Texture::new(id, path.clone());

    // Act
    let texture_ouput = TextureOutput::from(texture);

    // Assert
    assert_eq!(texture_ouput, TextureOutput { id, path })
}
