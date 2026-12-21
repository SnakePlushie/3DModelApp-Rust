use application::{
    dto::texture::get_textures_dto::GetTexturesDto,
    interfaces::r#in::texture::get_textures_interface::GetTexturesInterface,
    use_cases::texture::get_textures::GetTexturesUseCase as GetTexturesUseCaseTemplate,
};

use crate::{
    r#in::{
        output::texture::get_textures_output::GetTexturesOutput,
        presenters::{
            errors::presenter_error::PresenterError, presenter::Presenter,
            texture::get_textures_presenter::GetTexturesPresenter,
        },
    },
    out::heap::texture_heap_repository::TextureHeapRepository,
};

pub type GetTexturesUseCase = GetTexturesUseCaseTemplate<TextureHeapRepository>;
pub type GetTexturesService = GetTexturesServiceTemplate<GetTexturesUseCase, GetTexturesPresenter>;

#[derive(Clone, Debug, PartialEq)]
pub struct GetTexturesServiceTemplate<U, P> {
    use_case: U,
    presenter: P,
}

impl<U, P> GetTexturesServiceTemplate<U, P>
where
    U: GetTexturesInterface,
    P: Presenter<GetTexturesDto, GetTexturesOutput>,
{
    /// Constructor for GetTextures service
    pub fn new(use_case: U, presenter: P) -> Self {
        Self {
            use_case,
            presenter,
        }
    }

    /// Execute use case and get output
    pub fn get_textures(&mut self) -> Result<GetTexturesOutput, PresenterError> {
        self.use_case.execute(&mut self.presenter);

        self.presenter.get_output()
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/services/texture/get_textures_service_test.rs"]
pub mod tests;
