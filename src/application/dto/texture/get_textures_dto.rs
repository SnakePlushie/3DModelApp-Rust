use domain::entities::texture::Texture;

use crate::dto::dto::Dto;

#[derive(Debug, PartialEq)]
pub struct GetTexturesDto {
    pub textures: Vec<Texture>,
}

impl Dto for GetTexturesDto {}
