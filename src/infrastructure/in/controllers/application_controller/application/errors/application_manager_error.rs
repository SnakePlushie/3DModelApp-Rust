use std::fmt::Display;

use crate::r#in::controllers::application_controller::application::errors::{
    gpu_handler_error::GPUHandlerError, renderer_error::RendererError,
    surface_manager_error::SurfaceManagerError,
};

#[derive(Debug, Clone)]
pub enum ApplicationManagerError {
    SurfaceManagerError(SurfaceManagerError),
    GPUHandlerError(GPUHandlerError),
    RendererError(RendererError),
}

impl Display for ApplicationManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SurfaceManagerError(error) => {
                write!(f, "SurfaceManagerError: {}", error.to_string())
            }
            Self::GPUHandlerError(error) => {
                write!(f, "GPUHandlerError: {}", error.to_string())
            }
            Self::RendererError(error) => {
                write!(f, "RendererError: {}", error.to_string())
            }
        }
    }
}

impl From<SurfaceManagerError> for ApplicationManagerError {
    fn from(value: SurfaceManagerError) -> Self {
        Self::SurfaceManagerError(value)
    }
}

impl From<GPUHandlerError> for ApplicationManagerError {
    fn from(value: GPUHandlerError) -> Self {
        Self::GPUHandlerError(value)
    }
}

impl From<RendererError> for ApplicationManagerError {
    fn from(value: RendererError) -> Self {
        Self::RendererError(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_configuration_error_to_string_test() {
        let error = ApplicationManagerError::SurfaceManagerError(
            SurfaceManagerError::SurfaceConfigurationNotInitializedError,
        );
        assert_eq!(
            error.to_string(),
            "SurfaceManagerError: Surface configuration was not initialized"
        );
    }

    #[test]
    fn gpu_handler_error_to_string_test() {
        let error = ApplicationManagerError::GPUHandlerError(
            GPUHandlerError::GPUHandlerNotInitializedError,
        );
        assert_eq!(
            error.to_string(),
            "GPUHandlerError: GPU Handler was not initialized"
        );
    }

    #[test]
    fn renderer_error_to_string_test() {
        let error = ApplicationManagerError::RendererError(RendererError::GPUHandlerError(
            GPUHandlerError::GPUHandlerNotInitializedError,
        ));
        assert_eq!(
            error.to_string(),
            "RendererError: GPUHandlerError: GPU Handler was not initialized"
        );
    }
}
