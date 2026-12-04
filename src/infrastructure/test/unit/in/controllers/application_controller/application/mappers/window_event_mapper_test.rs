use mockall::mock;
use winit::{
    event::ElementState,
    keyboard::{Key, KeyCode, KeyLocation, PhysicalKey, SmolStr},
};

use crate::r#in::controllers::application_controller::application::errors::{
    gpu_handler_error::GPUHandlerError, renderer_error::RendererError,
    surface_manager_error::SurfaceManagerError,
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
fn new_window_event_mapper_test() {
    // Arrange
    let key_mapper = KeyMapper;

    // Act
    let window_event_mapper = WindowEventMapper::new(key_mapper);

    // Assert
    assert_eq!(window_event_mapper, WindowEventMapper(KeyMapper))
}

#[test]
fn to_window_action_close_requested_event_test() {
    // Arrange
    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);
    let event = WindowEvent::CloseRequested;
    let application_manager = &mut MockApplicationManager::new();

    // Expect
    application_manager
        .expect_request_close()
        .once()
        .returning(|| ());

    // Act
    window_event_mapper.to_window_action(event, application_manager);
}

#[test]
fn to_window_action_resize_request_test() {
    // Arrange
    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);
    let event = WindowEvent::Resized(PhysicalSize {
        width: 1,
        height: 4,
    });
    let application_manager = &mut MockApplicationManager::new();

    // Expect
    application_manager
        .expect_resize()
        .once()
        .returning(|_, _| Ok(()));

    // Act
    window_event_mapper.to_window_action(event, application_manager);
}

#[test]
fn to_window_action_resize_request_failure_test() {
    // Arrange
    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);
    let event = WindowEvent::Resized(PhysicalSize {
        width: 1,
        height: 4,
    });
    let application_manager = &mut MockApplicationManager::new();

    // Expect
    application_manager
        .expect_resize()
        .once()
        .returning(|_, _| {
            Err(ApplicationManagerError::SurfaceManagerError(
                SurfaceManagerError::InvalidPhysicalSizeError,
            ))
        });
    application_manager
        .expect_request_close()
        .once()
        .returning(|| ());

    // Act
    window_event_mapper.to_window_action(event, application_manager);
}

#[test]
fn to_window_action_redraw_request_test() {
    // Arrange
    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);
    let event = WindowEvent::RedrawRequested;
    let application_manager = &mut MockApplicationManager::new();

    // Expect
    application_manager
        .expect_render()
        .once()
        .returning(|| Ok(()));

    // Act
    window_event_mapper.to_window_action(event, application_manager);
}

#[test]
fn to_window_action_redraw_request_failure_test() {
    // Arrange
    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);
    let event = WindowEvent::RedrawRequested;
    let application_manager = &mut MockApplicationManager::new();

    // Expect
    application_manager.expect_render().once().returning(|| {
        Err(ApplicationManagerError::RendererError(
            RendererError::GPUHandlerError(GPUHandlerError::GPUHandlerNotInitializedError),
        ))
    });
    application_manager
        .expect_request_close()
        .once()
        .returning(|| ());

    // Act
    window_event_mapper.to_window_action(event, application_manager);
}

#[test]
fn keyboard_input_test() {
    // Arrange
    let key_mapper = KeyMapper;
    let window_event_mapper = WindowEventMapper::new(key_mapper);
    let event = KeyEvent {
        physical_key: PhysicalKey::Code(KeyCode::KeyD),
        logical_key: Key::Character(SmolStr::new("D")),
        location: KeyLocation::Standard,
        state: ElementState::Pressed,
        text: Some(SmolStr::new("D")),
        repeat: false,
    };
    let application_manager = &mut MockApplicationManager::new();

    // Act
    window_event_mapper.keyboard_input(&event, application_manager);
}
