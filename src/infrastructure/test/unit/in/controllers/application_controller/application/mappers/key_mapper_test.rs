use mockall::mock;
use winit::{
    event::ElementState,
    keyboard::{Key, KeyCode, KeyLocation, PhysicalKey, SmolStr},
};

use crate::r#in::controllers::application_controller::application::{
    errors::application_manager_error::ApplicationManagerError,
};

use super::*;

mock! {
    ApplicationManager {}

    impl PartialEq for ApplicationManager {
        fn eq(&self, other: &Self) -> bool {
            self.output == other.output
        }
    }

    impl ApplicationManager for ApplicationManager {
        fn is_close_requested(&self) -> bool;
        fn request_close(&mut self);
        fn render(&mut self) -> Result<(), ApplicationManagerError>;
        fn resize(&mut self, width: u32, height: u32) -> Result<(), ApplicationManagerError>;
    }
}

#[test]
fn new_key_mapper_test() {
    // Act
    let _ = KeyMapper;
}

#[test]
fn to_window_action_escape_test() {
    // Arrange
    let event = KeyEvent {
        physical_key: PhysicalKey::Code(KeyCode::Escape),
        logical_key: Key::Character(SmolStr::new("")),
        location: KeyLocation::Standard,
        state: ElementState::Pressed,
        text: None,
        repeat: false,
    };
    let key_mapper = KeyMapper;
    let application_manager = &mut MockApplicationManager::new();

    // Expect
    application_manager
        .expect_request_close()
        .once()
        .returning(|| ());

    // Act
    let result = key_mapper.to_window_action(&event, application_manager);

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), true);
}

#[test]
fn to_window_action_nothing_test() {
    // Arrange
    let event = KeyEvent {
        physical_key: PhysicalKey::Code(KeyCode::KeyD),
        logical_key: Key::Character(SmolStr::new("D")),
        location: KeyLocation::Standard,
        state: ElementState::Pressed,
        text: Some(SmolStr::new("D")),
        repeat: false,
    };
    let key_mapper = KeyMapper;
    let application_manager = &mut MockApplicationManager::new();

    // Act
    let result = key_mapper.to_window_action(&event, application_manager);

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), false);
}

#[test]
fn to_none_use_case_test() {
    // Arrange
    let event = KeyEvent {
        physical_key: PhysicalKey::Code(KeyCode::KeyD),
        logical_key: Key::Character(SmolStr::new("D")),
        location: KeyLocation::Standard,
        state: ElementState::Pressed,
        text: Some(SmolStr::new("D")),
        repeat: false,
    };
    let key_mapper = KeyMapper;

    // Act
    let result = key_mapper.to_use_case(&event);

    // Assert
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), false);
}
