use std::{cell::RefCell, rc::Rc, sync::Arc};
use winit::{dpi::PhysicalSize, window::Window};

use crate::r#in::controllers::application_controller::application::{
    errors::{gpu_handler_error::GPUHandlerError, surface_manager_error::SurfaceManagerError},
    helpers::surface_manager::SurfaceManager,
};

pub struct WindowManager {
    window: Arc<Window>,
    close_requested: bool,
    surface_manager: Rc<RefCell<SurfaceManager>>,
}

impl WindowManager {
    /// WindowManager constructor
    pub fn new(
        window: Arc<Window>,
        surface_manager: Rc<RefCell<SurfaceManager>>,
    ) -> Result<Self, GPUHandlerError> {
        Ok(Self {
            window,
            close_requested: false,
            surface_manager,
        })
    }

    /// Resize the window
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), SurfaceManagerError> {
        self.window.request_redraw();
        self.surface_manager.borrow_mut().resize(width, height)?;
        Ok(())
    }

    pub fn get_size(&self) -> PhysicalSize<u32> {
        self.window.inner_size()
    }

    /// Request close the window
    pub fn request_close(&mut self) {
        self.close_requested = true;
        // self.window.request_redraw();
    }

    /// Getter for close request
    pub fn get_close_requested(&self) -> bool {
        return self.close_requested;
    }
}
