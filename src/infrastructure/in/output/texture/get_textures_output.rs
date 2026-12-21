use crate::r#in::output::{output::Output, texture::texture_output::TextureOutput};

#[derive(Clone, Debug, PartialEq)]
pub struct GetTexturesOutput {
    pub value: Vec<TextureOutput>,
}

impl Output for GetTexturesOutput {}
