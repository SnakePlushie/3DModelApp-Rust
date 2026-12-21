use std::{fmt::Display, io::Error};

use image::ImageError;

use crate::r#in::controllers::application_controller::application::errors::gpu_handler_error::GPUHandlerError;

#[derive(Debug)]
pub enum TextureManagerError {
    IOError(Error),
    ImageError(ImageError),
    GPUHandlerError(GPUHandlerError),
    TextureDimensionsMismatchError,
}

impl Display for TextureManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IOError(error) => {
                write!(f, "IOError: {}", error.to_string())
            }
            Self::ImageError(error) => {
                write!(f, "ImageError: {}", error.to_string())
            }
            Self::GPUHandlerError(error) => {
                write!(f, "GPUHandlerError: {}", error.to_string())
            }
            Self::TextureDimensionsMismatchError => {
                write!(f, "Texture dimensions should all the same")
            }
        }
    }
}

impl From<Error> for TextureManagerError {
    fn from(value: Error) -> Self {
        Self::IOError(value)
    }
}

impl From<ImageError> for TextureManagerError {
    fn from(value: ImageError) -> Self {
        Self::ImageError(value)
    }
}

impl From<GPUHandlerError> for TextureManagerError {
    fn from(value: GPUHandlerError) -> Self {
        Self::GPUHandlerError(value)
    }
}

#[cfg(test)]
mod tests {
    use std::io;

    use super::*;

    #[test]
    fn io_error_to_string_test() {
        let error = TextureManagerError::IOError(io::ErrorKind::Interrupted.into());
        assert_eq!(error.to_string(), "IOError: operation interrupted");
    }

    #[test]
    fn gpu_handler_error_to_string_test() {
        let error =
            TextureManagerError::GPUHandlerError(GPUHandlerError::GPUHandlerNotInitializedError);
        assert_eq!(
            error.to_string(),
            "GPUHandlerError: GPU Handler was not initialized"
        );
    }

    #[test]
    fn texture_dimensions_mismatch_error_to_string_test() {
        let error = TextureManagerError::TextureDimensionsMismatchError;
        assert_eq!(error.to_string(), "Texture dimensions should all the same");
    }
}
