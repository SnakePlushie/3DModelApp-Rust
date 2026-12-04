use std::fmt::Display;

use wgpu::{RequestAdapterError, RequestDeviceError};

#[derive(Debug, Clone)]
pub enum GPUHandlerError {
    RequestAdapterError(RequestAdapterError),
    RequestDeviceError(RequestDeviceError),
    GPUHandlerNotInitializedError,
}

impl Display for GPUHandlerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RequestAdapterError(error) => {
                write!(f, "RequestAdapterError: {}", error.to_string())
            }
            Self::RequestDeviceError(error) => {
                write!(f, "RequestDeviceError: {}", error.to_string())
            }
            Self::GPUHandlerNotInitializedError => {
                write!(f, "GPU Handler was not initialized")
            }
        }
    }
}

impl From<RequestAdapterError> for GPUHandlerError {
    fn from(value: RequestAdapterError) -> Self {
        Self::RequestAdapterError(value)
    }
}

impl From<RequestDeviceError> for GPUHandlerError {
    fn from(value: RequestDeviceError) -> Self {
        Self::RequestDeviceError(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_configuration_not_initialized_error_to_string_test() {
        let error = GPUHandlerError::GPUHandlerNotInitializedError;
        assert_eq!(error.to_string(), "GPU Handler was not initialized");
    }
}
