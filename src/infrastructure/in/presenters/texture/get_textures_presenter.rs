use crate::r#in::{
    output::texture::{get_textures_output::GetTexturesOutput, texture_output::TextureOutput},
    presenters::{errors::presenter_error::PresenterError, presenter::Presenter},
};
use application::{
    dto::texture::get_textures_dto::GetTexturesDto,
    interfaces::r#in::presenter_core::Presenter as PresenterCore,
};

#[derive(Clone, Debug, PartialEq)]
pub struct GetTexturesPresenter {
    output: Option<GetTexturesOutput>,
}

impl GetTexturesPresenter {
    pub fn new() -> Self {
        Self { output: None }
    }
}

impl PresenterCore<GetTexturesDto> for GetTexturesPresenter {
    fn present(&mut self, dto: GetTexturesDto) {
        self.output = Some(GetTexturesOutput {
            value: dto
                .textures
                .into_iter()
                .map(|texture| TextureOutput::from(texture))
                .collect::<Vec<_>>(),
        });
    }
}

impl Presenter<GetTexturesDto, GetTexturesOutput> for GetTexturesPresenter {
    fn get_output(&self) -> Result<GetTexturesOutput, PresenterError> {
        self.output
            .clone()
            .ok_or(PresenterError::OutputNotInitializedError)
    }
}

#[cfg(test)]
#[path = "../../../test/unit/in/presenters/texture/get_textures_presenter_test.rs"]
pub mod tests;
