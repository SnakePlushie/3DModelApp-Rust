use std::{cell::RefCell, rc::Rc, sync::Arc};

use log::info;
use winit::window::Window;

use crate::r#in::controllers::application_controller::application::{
    errors::application_manager_error::ApplicationManagerError,
    helpers::{
        gpu_handler::GPUHandler, renderer::Renderer, surface_manager::SurfaceManager,
        texture_manager::TextureManager,
        r#trait::application_manager_trait::ApplicationManager as ApplicationManagerTrait,
        window_manager::WindowManager,
    },
};
use crate::r#in::services::{
    texture::get_textures_service::GetTexturesService,
    vertex::{
        get_vertex_indices_service::GetVertexIndicesService,
        get_vertices_service::GetVerticesService,
    },
};

pub struct ApplicationManager {
    renderer: Renderer,
    window_manager: Rc<RefCell<WindowManager>>,
}

impl ApplicationManager {
    // Constructor for the application manager (see ApplicationManager::create for the args)
    pub fn new(renderer: Renderer, window_manager: Rc<RefCell<WindowManager>>) -> Self {
        Self {
            renderer,
            window_manager,
        }
    }

    // Construstor helper for the application manager
    pub async fn create(
        window: Arc<Window>,
        get_vertices_service: GetVerticesService,
        get_vertex_indices_service: GetVertexIndicesService,
        get_textures_service: GetTexturesService,
    ) -> Result<(Renderer, Rc<RefCell<WindowManager>>), ApplicationManagerError> {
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

        let texture_manager = Rc::new(RefCell::new(TextureManager));

        let renderer = Renderer::new(
            gpu_handler,
            surface_manager,
            texture_manager,
            get_vertices_service,
            get_vertex_indices_service,
            get_textures_service,
        )?;

        Ok((renderer, window_manager))
    }
}

impl ApplicationManagerTrait for ApplicationManager {
    /// Getter for is close requested
    fn is_close_requested(&self) -> bool {
        self.window_manager.borrow().get_close_requested()
    }

    /// Make a close request
    fn request_close(&mut self) {
        self.window_manager.borrow_mut().request_close();
    }

    /// Render a frame
    fn render(&mut self) -> Result<(), ApplicationManagerError> {
        self.renderer.render()?;
        Ok(())
    }

    /// Resize
    fn resize(&mut self, width: u32, height: u32) -> Result<(), ApplicationManagerError> {
        self.window_manager.borrow_mut().resize(width, height)?;
        Ok(())
    }
}
