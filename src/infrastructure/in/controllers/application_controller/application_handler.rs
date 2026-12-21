use crate::r#in::controllers::application_controller::application::helpers::application_manager::ApplicationManager;

use super::application::app::App;

use std::sync::Arc;
use winit::{
    application::ApplicationHandler, event::*, event_loop::ActiveEventLoop, window::Window,
};

/// Implementation for the application (handle thrown events)
impl ApplicationHandler<ApplicationManager> for App
where
    ApplicationManager: 'static,
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        // Pollster = await window creation
        let result = pollster::block_on(ApplicationManager::create(
            window,
            self.get_get_vertices_service(),
            self.get_get_vertex_indices_service(),
            self.get_get_textures_service(),
        ));

        let (renderer, window_manager) = match result {
            Ok(result) => result,
            Err(error) => panic!("{}", &error.to_string()),
        };

        self.set_application_manager(Some(ApplicationManager::new(renderer, window_manager)));
    }

    #[allow(unused_mut)]
    fn user_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        mut new_application_manager: ApplicationManager,
    ) {
        self.set_application_manager(Some(new_application_manager));
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        self.process_window_event(event_loop, event);
    }
}
