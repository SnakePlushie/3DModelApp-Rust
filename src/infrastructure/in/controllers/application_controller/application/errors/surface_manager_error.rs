use std::fmt::Display;

use wgpu::CreateSurfaceError;

use crate::r#in::controllers::application_controller::application::errors::gpu_handler_error::GPUHandlerError;

#[derive(Debug, Clone)]
pub enum SurfaceManagerError {
    CreateSurfaceError(CreateSurfaceError),
    SurfaceConfigurationNotInitializedError,
    WindowManagerNotSetError,
    GPUHandlerError(GPUHandlerError),
    InvalidPhysicalSizeError,
}

impl Display for SurfaceManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CreateSurfaceError(error) => {
                write!(f, "CreateSurfaceError: {}", error.to_string())
            }
            Self::SurfaceConfigurationNotInitializedError => {
                write!(f, "Surface configuration was not initialized")
            }
            Self::WindowManagerNotSetError => {
                write!(f, "window manager was not set")
            }
            Self::GPUHandlerError(error) => {
                write!(f, "GPUHandlerError: {}", error.to_string())
            }
            Self::InvalidPhysicalSizeError => {
                write!(f, "Window size (x or y) cannot be negative")
            }
        }
    }
}

impl From<CreateSurfaceError> for SurfaceManagerError {
    fn from(value: CreateSurfaceError) -> Self {
        Self::CreateSurfaceError(value)
    }
}

impl From<GPUHandlerError> for SurfaceManagerError {
    fn from(value: GPUHandlerError) -> Self {
        Self::GPUHandlerError(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_configuration_not_initialized_error_to_string_test() {
        let error = SurfaceManagerError::SurfaceConfigurationNotInitializedError;
        assert_eq!(
            error.to_string(),
            "Surface configuration was not initialized"
        );
    }

    #[test]
    fn window_manager_not_set_error_to_string_test() {
        let error = SurfaceManagerError::WindowManagerNotSetError;
        assert_eq!(error.to_string(), "window manager was not set");
    }

    #[test]
    fn gpu_handler_error_to_string_test() {
        let error =
            SurfaceManagerError::GPUHandlerError(GPUHandlerError::GPUHandlerNotInitializedError);
        assert_eq!(
            error.to_string(),
            "GPUHandlerError: GPU Handler was not initialized"
        );
    }

    #[test]
    fn invalid_physical_size_error_to_string_test() {
        let error = SurfaceManagerError::InvalidPhysicalSizeError;
        assert_eq!(error.to_string(), "Window size (x or y) cannot be negative");
    }
}
