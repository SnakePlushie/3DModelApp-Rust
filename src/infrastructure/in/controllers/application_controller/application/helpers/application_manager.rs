use std::{cell::RefCell, rc::Rc, sync::Arc};

use log::info;
use winit::window::Window;

use crate::r#in::{
    controllers::application_controller::application::{
        errors::application_manager_error::ApplicationManagerError,
        helpers::{
            gpu_handler::GPUHandler, renderer::Renderer, surface_manager::SurfaceManager,
            window_manager::WindowManager,
        },
    },
    services::vertex::vertex_service::VertexService,
};

pub struct ApplicationManager {
    renderer: Renderer,
    window_manager: Rc<RefCell<WindowManager>>,
}

impl ApplicationManager {
    pub async fn new(window: Arc<Window>, vertex_service: &mut VertexService) -> Self {
        let result = Self::create(window, vertex_service).await;

        match result {
            Ok(application_manager) => application_manager,
            Err(error) => panic!("{}", &error.to_string()),
        }
    }
    pub async fn create(
        window: Arc<Window>,
        vertex_service: &mut VertexService,
    ) -> Result<Self, ApplicationManagerError> {
        info!("New application manager");

        let gpu_handler = Rc::new(RefCell::new(GPUHandler::new()));

        let surface_manager = Rc::new(RefCell::new(SurfaceManager::new(
            gpu_handler.clone(),
            window.clone(),
        )?));

        let window_manager = Rc::new(RefCell::new(WindowManager::new(
            window,
            surface_manager.clone(),
        )?));

        surface_manager
            .borrow_mut()
            .set_window_manager(window_manager.clone());

        gpu_handler
            .borrow_mut()
            .init(surface_manager.borrow().get_surface())
            .await?;

        surface_manager.borrow_mut().init_surface_configuration()?;

        let renderer = Renderer::new(gpu_handler, Rc::clone(&surface_manager), vertex_service)?;

        Ok(Self {
            renderer,
            window_manager,
        })
    }

    /// Getter for is close requested
    pub fn is_close_requested(&self) -> bool {
        self.window_manager.borrow().get_close_requested()
    }

    pub fn request_close(&mut self) {
        self.window_manager.borrow_mut().request_close();
    }

    /// Render a frame
    pub fn render(&mut self) -> Result<(), ApplicationManagerError> {
        self.renderer.render()?;
        Ok(())
    }

    /// Resize
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), ApplicationManagerError> {
        self.window_manager.borrow_mut().resize(width, height)?;
        Ok(())
    }
}
