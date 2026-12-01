use infrastructure::r#in::{
    controllers::application_controller::application::{
        app::App,
        mappers::{key_mapper::KeyMapper, window_event_mapper::WindowEventMapper},
    },
    services::vertex::vertex_service::VertexService,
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
    let vertex_service = VertexService::new();
    let mut app = App::new(window_event_mapper, vertex_service);

    event_loop.run_app(&mut app)?;

    Ok(())
}
