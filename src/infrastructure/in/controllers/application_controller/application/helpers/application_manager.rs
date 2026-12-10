use std::{cell::RefCell, rc::Rc, sync::Arc};

use application::use_cases::vertex::get_vertex_index::GetVertexIndicesUseCase;
use application::use_cases::vertex::get_vertices::GetVerticesUseCase;
use log::info;
use winit::window::Window;

use crate::r#in::controllers::application_controller::application::helpers::r#trait::application_manager_trait::ApplicationManager as ApplicationManagerTrait;
use crate::r#in::presenters::vertex::get_vertex_indices_presenter::GetVertexIndicesPresenter;
use crate::r#in::services::vertex::get_vertex_indices_service::GetVertexIndicesService;
use crate::r#in::services::vertex::get_vertices_service::GetVerticesService;
use crate::r#in::{
    controllers::application_controller::application::{
        errors::application_manager_error::ApplicationManagerError,
        helpers::{
            gpu_handler::GPUHandler, renderer::Renderer, surface_manager::SurfaceManager,
            window_manager::WindowManager,
        },
    },
    presenters::vertex::get_vertices_presenter::GetVerticesPresenter,
};
use crate::out::heap::vertex_heap_repository::VertexHeapRepository;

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
        get_vertices_service: GetVerticesService<
            '_,
            GetVerticesUseCase<'_, VertexHeapRepository>,
            GetVerticesPresenter,
        >,
        get_vertex_indices_service: &mut GetVertexIndicesService<
            GetVertexIndicesUseCase<VertexHeapRepository>,
            GetVertexIndicesPresenter,
        >,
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

        let renderer = Renderer::new(
            gpu_handler,
            Rc::clone(&surface_manager),
            get_vertices_service,
            get_vertex_indices_service.clone(),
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
