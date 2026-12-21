use domain::entities::texture::Texture;

use crate::r#in::output::texture::texture_output::TextureOutput;

impl From<Texture> for TextureOutput {
    fn from(texture: Texture) -> Self {
        Self {
            id: *texture.get_id(),
            path: texture.get_path().clone(),
        }
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/presenters/texture/texture_presenter_test.rs"]
pub mod tests;
