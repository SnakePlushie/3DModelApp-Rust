use crate::value_objects::{
    color::Color, position::Position, texture_coordinates::TextureCoordinates,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Vertex {
    position: Position,
    color: Color,
    texture_id: u32,
    texture_coordinates: TextureCoordinates,
}

impl Vertex {
    /// Vertex constructor
    pub fn new(
        position: Position,
        color: Option<Color>,
        texture_id: Option<u32>,
        texture_coordinates: Option<TextureCoordinates>,
    ) -> Self {
        Self {
            position,
            color: color.unwrap_or(Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
            }),
            texture_id: texture_id.unwrap_or(0),
            texture_coordinates: texture_coordinates
                .unwrap_or(TextureCoordinates { u: 0.0, v: 0.0 }),
        }
    }

    /// Getter for the position
    pub fn get_position(&self) -> &Position {
        &self.position
    }

    /// Getter for the color
    pub fn get_color(&self) -> &Color {
        &self.color
    }

    /// Getter for the texture coordinates
    pub fn get_texture_id(&self) -> &u32 {
        &self.texture_id
    }

    /// Getter for the texture coordinates
    pub fn get_texture_coordinates(&self) -> &TextureCoordinates {
        &self.texture_coordinates
    }

    /// Setter for the position
    pub fn set_position(&mut self, position: Position) {
        self.position = position;
    }

    /// Setter for the color
    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }
}

#[cfg(test)]
#[path = "../test/unit/entities/vertex_test.rs"]
mod tests;
