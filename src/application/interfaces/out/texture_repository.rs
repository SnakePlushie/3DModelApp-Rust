use domain::entities::texture::Texture;
#[cfg(test)]
use mockall::automock;

#[cfg_attr(test, automock)]
pub trait TextureRepository {
    /// Getter for the textures
    fn get_textures(&self) -> Vec<Texture>;

    /// Create a texture and add it to the repository
    ///
    /// Returns id of the new texture or id of existing texture with the same path
    fn create_texture(&mut self, path: String) -> u32;
}
