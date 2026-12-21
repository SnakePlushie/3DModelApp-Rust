use crate::{
    dto::texture::get_textures_dto::GetTexturesDto, interfaces::r#in::presenter_core::Presenter,
};

pub trait GetTexturesInterface {
    /// Use case interface to get textures
    fn execute(&self, presenter: &mut dyn Presenter<GetTexturesDto>);
}
