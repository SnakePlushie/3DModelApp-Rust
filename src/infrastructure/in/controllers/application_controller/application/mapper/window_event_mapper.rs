use crate::r#in::controllers::application_controller::application::errors::application_manager_error::ApplicationManagerError;
use crate::r#in::controllers::application_controller::application::helpers::application_manager::ApplicationManager;

use super::key_mapper::KeyMapper;

use winit::dpi::PhysicalSize;
use winit::event::{KeyEvent, WindowEvent};

pub struct WindowEventMapper(KeyMapper);

impl WindowEventMapper {
    /// WindowEventMapper constructor
    pub fn new(key_mapper: KeyMapper) -> Self {
        Self(key_mapper)
    }

    /// Map WindowEvent to a window action
    pub fn to_window_action(
        &self,
        event: WindowEvent,
        application_manager: &mut ApplicationManager,
    ) {
        match event {
            WindowEvent::CloseRequested => self.close_request(application_manager),
            WindowEvent::Resized(size) => self.resize_request(application_manager, size),
            WindowEvent::RedrawRequested => self.redraw_request(application_manager),
            WindowEvent::KeyboardInput { event, .. } => {
                self.keyboard_input(&event, application_manager)
            }
            _ => {}
        }
    }

    /// RedrawRequested WindowEvent process
    fn close_request(&self, application_manager: &mut ApplicationManager) {
        application_manager.request_close();
    }

    /// Resized WindowEvent process
    fn resize_request(
        &self,
        application_manager: &mut ApplicationManager,
        size: PhysicalSize<u32>,
    ) {
        Self::ok_or_log_and_exit(
            application_manager.resize(size.width, size.height),
            application_manager,
        );
    }

    /// RedrawRequested WindowEvent process
    fn redraw_request(&self, application_manager: &mut ApplicationManager) {
        Self::ok_or_log_and_exit(application_manager.render(), application_manager);
    }

    /// KeyboardInput WindowEvent process
    fn keyboard_input(&self, event: &KeyEvent, application_manager: &mut ApplicationManager) {
        if let Ok(false) = self.0.to_use_case(event) {
            let _ = self.0.to_window_action(event, application_manager);
        }
    }

    fn ok_or_log_and_exit(
        result: Result<(), ApplicationManagerError>,
        application_manager: &mut ApplicationManager,
    ) {
        match result {
            Ok(_) => {}
            Err(e) => {
                log::error!("{e:?}");
                application_manager.request_close();
            }
        }
    }
}
