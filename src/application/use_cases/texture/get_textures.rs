use std::{cell::RefCell, rc::Rc};

use crate::{
    dto::texture::get_textures_dto::GetTexturesDto,
    interfaces::{
        r#in::{presenter_core::Presenter, texture::get_textures_interface::GetTexturesInterface},
        out::texture_repository::TextureRepository,
    },
};

#[derive(Clone, Debug, PartialEq)]
pub struct GetTexturesUseCase<VR>
where
    VR: TextureRepository,
{
    texture_repository: Rc<RefCell<VR>>,
}

impl<VR> GetTexturesUseCase<VR>
where
    VR: TextureRepository,
{
    pub fn new(texture_repository: Rc<RefCell<VR>>) -> Self {
        Self { texture_repository }
    }
}

impl<VR> GetTexturesInterface for GetTexturesUseCase<VR>
where
    VR: TextureRepository,
{
    /// Use case to get textures
    fn execute(&self, presenter: &mut dyn Presenter<GetTexturesDto>) {
        presenter.present(GetTexturesDto {
            textures: self.texture_repository.borrow().get_textures(),
        })
    }
}

#[cfg(test)]
#[path = "../../test/unit/use_cases/texture/get_textures_test.rs"]
mod tests;
