use log::{error, info};
use std::{cell::RefCell, rc::Rc, sync::Arc};
use wgpu::{
    CurrentSurfaceTexture, Surface, SurfaceColorSpace, SurfaceConfiguration, SurfaceTexture,
    TextureUsages,
};
use winit::{dpi::PhysicalSize, window::Window};

use crate::r#in::controllers::application_controller::application::{
    errors::surface_manager_error::SurfaceManagerError,
    helpers::{gpu_handler::GPUHandler, window_manager::WindowManager},
};

pub struct SurfaceManager {
    surface: Surface<'static>, // Connection between the application window and the GPU. Defines the area where rendered images will be displayed.
    surface_configuration: Option<SurfaceConfiguration>,
    is_surface_configured: bool,
    window_manager: Option<Rc<RefCell<WindowManager>>>,
    gpu_handler: Rc<RefCell<GPUHandler>>,
}

impl SurfaceManager {
    /// SurfaceManager constructor
    pub fn new(
        gpu_handler: Rc<RefCell<GPUHandler>>,
        window: Arc<Window>,
    ) -> Result<Self, SurfaceManagerError> {
        let surface = gpu_handler
            .borrow()
            .get_wgpu_instance()
            .create_surface(window.clone())?;

        Ok(Self {
            surface,
            surface_configuration: None,
            is_surface_configured: false,
            window_manager: None,
            gpu_handler,
        })
    }

    /// Setter for the window manager
    pub fn set_window_manager(&mut self, window_manager: Rc<RefCell<WindowManager>>) {
        self.window_manager = Some(window_manager);
    }

    /// Init for the surface configuration
    pub fn init_surface_configuration(&mut self) -> Result<(), SurfaceManagerError> {
        let window_manager = self
            .window_manager
            .as_mut()
            .ok_or(SurfaceManagerError::WindowManagerNotSetError)?;

        let size: PhysicalSize<u32> = window_manager.borrow().get_size();

        let surface_capabilities = self
            .get_surface()
            .get_capabilities(self.gpu_handler.borrow().get_gpu_adapter()?);

        // Shader code in this tutorial assumes an sRGB surface texture. Using a different
        // one will result in all the colors coming out darker. If you want to support non
        // sRGB surfaces, you'll need to account for that when drawing to the frame.
        let surface_format = surface_capabilities
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_capabilities.formats[0]);

        // Config of the window
        self.surface_configuration = Some(SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_capabilities.present_modes[0],
            alpha_mode: surface_capabilities.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: SurfaceColorSpace::Auto,
        });

        Ok(())
    }

    /// Getter for the window surface
    pub fn get_surface(&self) -> &Surface<'_> {
        &self.surface
    }

    /// Is surface configured getter
    pub fn is_surface_configured(&self) -> bool {
        self.is_surface_configured
    }

    /// Getter for the surface configuration
    pub fn get_surface_configuration(&self) -> Result<&SurfaceConfiguration, SurfaceManagerError> {
        match &self.surface_configuration {
            Some(surface_configuration) => Ok(surface_configuration),
            None => Err(SurfaceManagerError::SurfaceConfigurationNotInitializedError),
        }
    }

    /// Getter for the current surface texture = drawable frame
    pub fn get_surface_texture(&mut self) -> Option<SurfaceTexture> {
        match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(surface_texture) => Some(surface_texture),
            CurrentSurfaceTexture::Suboptimal(surface_texture) => Some(surface_texture),
            CurrentSurfaceTexture::Timeout
            | CurrentSurfaceTexture::Occluded
            | CurrentSurfaceTexture::Validation => {
                // Skip this frame
                return None;
            }
            CurrentSurfaceTexture::Outdated => {
                if let Err(error) = self.configure_surface() {
                    error!("get surface texture error :{}", error.to_string());
                }
                return None;
            }
            CurrentSurfaceTexture::Lost => {
                // You could recreate the devices and all resources
                // created with it here, but we'll just bail
                info!("Lost device");
                return None;
            }
        }
    }

    /// Resize the surface
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), SurfaceManagerError> {
        if width > 0 && height > 0 {
            if let Some(surface_configuration) = &mut self.surface_configuration {
                surface_configuration.width = width;
                surface_configuration.height = height;
            }
            self.configure_surface()?;
            self.is_surface_configured = true;
            Ok(())
        } else {
            Err(SurfaceManagerError::InvalidPhysicalSizeError)
        }
    }

    /// Update the surface state
    pub fn configure_surface(&mut self) -> Result<(), SurfaceManagerError> {
        self.surface.configure(
            self.gpu_handler.borrow().get_device()?,
            self.get_surface_configuration()?,
        );
        self.is_surface_configured = true;
        Ok(())
    }
}
