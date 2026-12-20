use std::fmt::Display;

use crate::r#in::controllers::application_controller::application::errors::{
    gpu_handler_error::GPUHandlerError, surface_manager_error::SurfaceManagerError,
    texture_manager_error::TextureManagerError,
};

#[derive(Debug)]
pub enum RendererError {
    SurfaceManagerError(SurfaceManagerError),
    GPUHandlerError(GPUHandlerError),
    TextureManagerError(TextureManagerError),
}

impl Display for RendererError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SurfaceManagerError(error) => {
                write!(f, "SurfaceManagerError: {}", error.to_string())
            }
            Self::GPUHandlerError(error) => {
                write!(f, "GPUHandlerError: {}", error.to_string())
            }
            Self::TextureManagerError(error) => {
                write!(f, "TextureManagerError: {}", error.to_string())
            }
        }
    }
}

impl From<SurfaceManagerError> for RendererError {
    fn from(value: SurfaceManagerError) -> Self {
        Self::SurfaceManagerError(value)
    }
}

impl From<GPUHandlerError> for RendererError {
    fn from(value: GPUHandlerError) -> Self {
        Self::GPUHandlerError(value)
    }
}

impl From<TextureManagerError> for RendererError {
    fn from(value: TextureManagerError) -> Self {
        Self::TextureManagerError(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_configuration_error_to_string_test() {
        let error = RendererError::SurfaceManagerError(
            SurfaceManagerError::SurfaceConfigurationNotInitializedError,
        );
        assert_eq!(
            error.to_string(),
            "SurfaceManagerError: Surface configuration was not initialized"
        );
    }

    #[test]
    fn gpu_handler_error_to_string_test() {
        let error = RendererError::GPUHandlerError(GPUHandlerError::GPUHandlerNotInitializedError);
        assert_eq!(
            error.to_string(),
            "GPUHandlerError: GPU Handler was not initialized"
        );
    }
}
