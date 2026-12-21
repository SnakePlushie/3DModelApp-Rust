#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    id: u32,
    path: String,
}

impl Texture {
    /// Texture constructor
    pub fn new(id: u32, path: String) -> Self {
        Self { id, path }
    }

    /// Getter for the texture id
    pub fn get_id(&self) -> &u32 {
        &self.id
    }

    /// Getter for the texture path
    pub fn get_path(&self) -> &String {
        &self.path
    }
}

#[cfg(test)]
#[path = "../test/unit/entities/texture_test.rs"]
mod tests;
