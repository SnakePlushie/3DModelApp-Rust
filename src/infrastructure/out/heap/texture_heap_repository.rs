use std::vec;

use application::interfaces::out::texture_repository::TextureRepository;
use domain::entities::texture::Texture;

#[derive(Clone, Debug, PartialEq)]
pub struct TextureHeapRepository {
    textures: Vec<Texture>,
}

impl TextureHeapRepository {
    pub fn new() -> Self {
        Self { textures: vec![] }
    }
}

impl TextureRepository for TextureHeapRepository {
    fn get_textures(&self) -> Vec<Texture> {
        self.textures.clone()
    }

    fn create_texture(&mut self, path: String) -> u32 {
        let texture = self
            .textures
            .iter()
            .find(|&texture| texture.get_path() == &path);

        if texture.is_some() {
            return *texture.unwrap().get_id();
        }

        let id = (self.textures.len() + 1) as u32;
        self.textures.push(Texture::new(id, path));

        id
    }
}

#[cfg(test)]
#[path = "../../test/unit/out/heap/texture_heap_repository_test.rs"]
pub mod tests;
