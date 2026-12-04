use crate::r#in::controllers::application_controller::application::errors::application_manager_error::ApplicationManagerError;

pub trait ApplicationManager {
    /// Getter for is close requested
    fn is_close_requested(&self) -> bool;

    /// Make a close request
    fn request_close(&mut self);

    /// Render a frame
    fn render(&mut self) -> Result<(), ApplicationManagerError>;

    /// Resize
    fn resize(&mut self, width: u32, height: u32) -> Result<(), ApplicationManagerError>;
}
