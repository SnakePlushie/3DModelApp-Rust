use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;

use crate::r#in::controllers::application_controller::application::helpers::application_manager::ApplicationManager;
use crate::r#in::services::vertex::vertex_service::VertexService;

use super::mappers::window_event_mapper::WindowEventMapper;

pub struct App {
    application_manager: Option<ApplicationManager>,
    window_event_mapper: WindowEventMapper,
    vertex_service: VertexService,
}

impl App {
    /// WindowEventMapper constructor
    pub fn new(window_event_mapper: WindowEventMapper, vertex_service: VertexService) -> Self {
        Self {
            application_manager: None,
            window_event_mapper,
            vertex_service,
        }
    }

    /// Getter for the verte service
    pub fn get_vertex_service(&self) -> VertexService {
        self.vertex_service.clone()
    }

    /// Setter for a application manager
    pub fn set_application_manager(&mut self, application_manager: Option<ApplicationManager>) {
        self.application_manager = application_manager;
    }

    /// Process a window event
    pub fn process_window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        let application_manager: &mut ApplicationManager = match &mut self.application_manager {
            Some(canvas) => canvas,
            None => return,
        };

        if application_manager.is_close_requested() {
            event_loop.exit();
            return;
        }

        self.window_event_mapper
            .to_window_action(event, application_manager);
    }
}
