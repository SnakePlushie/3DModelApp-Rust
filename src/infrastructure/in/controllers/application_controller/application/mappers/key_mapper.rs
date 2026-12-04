use crate::r#in::controllers::application_controller::application::{
    helpers::r#trait::application_manager_trait::ApplicationManager,
    mappers::key_event_type::KeyEvent,
};

use log::error;
use winit::{
    event::ElementState,
    keyboard::{KeyCode, PhysicalKey},
};

#[derive(Clone, Debug, PartialEq)]
pub struct KeyMapper;

impl KeyMapper {
    /// Extract code and key state
    fn get_code_and_state(&self, event: &KeyEvent) -> Result<(KeyCode, ElementState), String> {
        if let KeyEvent {
            physical_key: PhysicalKey::Code(code),
            state: key_state,
            ..
        } = event
        {
            return Ok((code.clone(), key_state.clone()));
        }
        let error = "App Error: Event is not processable";

        error!("{error}");
        Err(String::from(error))
    }

    /// Map KeyEvent to window action
    pub fn to_window_action(
        &self,
        event: &KeyEvent,
        application_manager: &mut impl ApplicationManager,
    ) -> Result<bool, String> {
        let (code, key_state) = self.get_code_and_state(event)?;

        match (code, key_state.is_pressed()) {
            (KeyCode::Escape, true) => {
                application_manager.request_close();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Map KeyEvent to use case
    pub fn to_use_case(&self, event: &KeyEvent) -> Result<bool, String> {
        let (code, key_state) = self.get_code_and_state(event)?;
        match (code, key_state.is_pressed()) {
            _ => Ok(false),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../test/unit/in/controllers/application_controller/application/mappers/key_mapper_test.rs"]
pub mod tests;
