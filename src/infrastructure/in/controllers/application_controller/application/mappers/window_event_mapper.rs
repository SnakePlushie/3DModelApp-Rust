use crate::r#in::controllers::application_controller::application::errors::application_manager_error::ApplicationManagerError;
use crate::r#in::controllers::application_controller::application::helpers::r#trait::application_manager_trait::ApplicationManager;
use crate::r#in::controllers::application_controller::application::mappers::key_event_type::KeyEvent;

use super::key_mapper::KeyMapper;

use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;

#[derive(Clone, Debug, PartialEq)]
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
        application_manager: &mut impl ApplicationManager,
    ) {
        match event {
            WindowEvent::CloseRequested => self.close_request(application_manager),
            WindowEvent::Resized(size) => self.resize_request(application_manager, size),
            WindowEvent::RedrawRequested => self.redraw_request(application_manager),
            WindowEvent::KeyboardInput { event, .. } => {
                self.keyboard_input(&KeyEvent::from(event), application_manager)
            }
            _ => {}
        }
    }

    /// RedrawRequested WindowEvent process
    fn close_request(&self, application_manager: &mut impl ApplicationManager) {
        application_manager.request_close();
    }

    /// Resized WindowEvent process
    fn resize_request(
        &self,
        application_manager: &mut impl ApplicationManager,
        size: PhysicalSize<u32>,
    ) {
        Self::ok_or_log_and_exit(
            application_manager.resize(size.width, size.height),
            application_manager,
        );
    }

    /// RedrawRequested WindowEvent process
    fn redraw_request(&self, application_manager: &mut impl ApplicationManager) {
        Self::ok_or_log_and_exit(application_manager.render(), application_manager);
    }

    /// KeyboardInput WindowEvent process
    fn keyboard_input(&self, event: &KeyEvent, application_manager: &mut impl ApplicationManager) {
        if let Ok(false) = self.0.to_use_case(event) {
            let _ = self.0.to_window_action(event, application_manager);
        }
    }

    /// Log on error and close the app
    fn ok_or_log_and_exit(
        result: Result<(), ApplicationManagerError>,
        application_manager: &mut impl ApplicationManager,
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

#[cfg(test)]
#[path = "../../../../../test/unit/in/controllers/application_controller/application/mappers/window_event_mapper_test.rs"]
pub mod tests;
