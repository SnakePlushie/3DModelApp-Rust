use std::{cell::RefCell, rc::Rc};

use application::use_cases::vertex::{
    get_vertex_index::GetVertexIndicesUseCase, get_vertices::GetVerticesUseCase,
};
use infrastructure::{
    r#in::{
        controllers::application_controller::application::{
            app::App,
            mappers::{key_mapper::KeyMapper, window_event_mapper::WindowEventMapper},
        },
        presenters::vertex::{
            get_vertex_indices_presenter::GetVertexIndicesPresenter,
            get_vertices_presenter::GetVerticesPresenter,
        },
        services::vertex::{
            get_vertex_indices_service::GetVertexIndicesService,
            get_vertices_service::GetVerticesService,
        },
    },
    out::heap::vertex_heap_repository::VertexHeapRepository,
};

use winit::{error::EventLoopError, event_loop::EventLoop};

fn main() {
    println!("Hello World");
    let _ = start().inspect_err(|err| println!("App Error: {err:#?}"));
}

fn start() -> Result<(), EventLoopError> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    let event_loop = EventLoop::with_user_event().build()?;

    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);

    let vertex_repository = Rc::new(RefCell::new(VertexHeapRepository::new()));

    let get_vertices_use_case = GetVerticesUseCase::new(vertex_repository.clone());
    let get_vertices_presenter = GetVerticesPresenter::new();
    let get_vertices_service =
        GetVerticesService::new(get_vertices_use_case, get_vertices_presenter);

    let get_vertex_indices_use_case = GetVertexIndicesUseCase::new(vertex_repository.clone());
    let get_vertex_indices_presenter = GetVertexIndicesPresenter::new();
    let get_vertex_indices_service =
        GetVertexIndicesService::new(get_vertex_indices_use_case, get_vertex_indices_presenter);

    let mut app = App::new(
        window_event_mapper,
        get_vertices_service,
        get_vertex_indices_service,
    );

    event_loop.run_app(&mut app)?;

    Ok(())
}
