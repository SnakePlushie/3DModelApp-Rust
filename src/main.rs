mod init;

use infrastructure::r#in::controllers::application_controller::application::app::App;

use winit::{error::EventLoopError, event_loop::EventLoop};

use crate::init::{factory::Factory, scene::InitScene};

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
        Factory::get_textures_service(),
    );

    let vertex_repository = Factory::get_vertex_repository();
    let texture_repository = Factory::get_texture_repository();
    InitScene::init(vertex_repository, texture_repository);

    event_loop.run_app(&mut app)?;

    Ok(())
}
