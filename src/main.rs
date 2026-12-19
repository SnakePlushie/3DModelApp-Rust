use std::{cell::RefCell, rc::Rc};

mod init;
use init::factory::Factory;

use application::use_cases::vertex::{
    get_vertex_index::GetVertexIndicesUseCase, get_vertices::GetVerticesUseCase,
};
use infrastructure::{
    r#in::{
        controllers::application_controller::application::app::App,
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

    let mut app = App::new(
        Factory::get_window_event_mapper(),
        Factory::get_vertices_service(),
        Factory::get_vertex_indices_service(),
    );

    event_loop.run_app(&mut app)?;

    Ok(())
}
