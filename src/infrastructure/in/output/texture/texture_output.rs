use crate::r#in::output::output::Output;

#[repr(C)]
#[derive(Clone, Debug, PartialEq)]
pub struct TextureOutput {
    pub id: u32,
    pub path: String,
}

impl Output for TextureOutput {}
