use application::use_cases::vertex::get_vertex_index::GetVertexIndicesUseCase;
use application::use_cases::vertex::get_vertices::GetVerticesUseCase;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;

use crate::r#in::controllers::application_controller::application::helpers::application_manager::ApplicationManager;
use crate::r#in::controllers::application_controller::application::helpers::r#trait::application_manager_trait::ApplicationManager as ApplicationManagerTrait;
use crate::r#in::presenters::vertex::get_vertex_indices_presenter::GetVertexIndicesPresenter;
use crate::r#in::presenters::vertex::get_vertices_presenter::GetVerticesPresenter;
use crate::r#in::services::vertex::get_vertex_indices_service::GetVertexIndicesService;
use crate::r#in::services::vertex::get_vertices_service::GetVerticesService;
use crate::out::heap::vertex_heap_repository::VertexHeapRepository;

use super::mappers::window_event_mapper::WindowEventMapper;

pub struct App<'a> {
    application_manager: Option<ApplicationManager>,
    window_event_mapper: WindowEventMapper,
    get_vertices_service:
        GetVerticesService<'a, GetVerticesUseCase<'a, VertexHeapRepository>, GetVerticesPresenter>,
    get_vertex_indices_service: GetVertexIndicesService<
        GetVertexIndicesUseCase<VertexHeapRepository>,
        GetVertexIndicesPresenter,
    >,
}

impl<'a> App<'a> {
    /// WindowEventMapper constructor
    pub fn new(
        window_event_mapper: WindowEventMapper,
        get_vertices_service: GetVerticesService<
            'a,
            GetVerticesUseCase<'a, VertexHeapRepository>,
            GetVerticesPresenter,
        >,
        get_vertex_indices_service: GetVertexIndicesService<
            GetVertexIndicesUseCase<VertexHeapRepository>,
            GetVertexIndicesPresenter,
        >,
    ) -> Self {
        Self {
            application_manager: None,
            window_event_mapper,
            get_vertices_service,
            get_vertex_indices_service,
        }
    }

    /// Getter for the 'get vertices service'
    pub fn get_get_vertices_service(
        &self,
    ) -> GetVerticesService<'_, GetVerticesUseCase<'_, VertexHeapRepository>, GetVerticesPresenter>
    {
        self.get_vertices_service.clone()
    }

    /// Getter for the 'get vertex indices service'
    pub fn get_get_vertex_indices_service(
        &self,
    ) -> GetVertexIndicesService<
        GetVertexIndicesUseCase<VertexHeapRepository>,
        GetVertexIndicesPresenter,
    > {
        self.get_vertex_indices_service.clone()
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
