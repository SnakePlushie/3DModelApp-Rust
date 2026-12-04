use winit::{
    event::{ElementState, KeyEvent as WinitKeyEvent},
    keyboard::{Key, KeyLocation, PhysicalKey, SmolStr},
};

pub struct KeyEvent {
    pub physical_key: PhysicalKey,
    pub logical_key: Key,
    pub location: KeyLocation,
    pub state: ElementState,
    pub text: Option<SmolStr>,
    pub repeat: bool,
}

impl From<WinitKeyEvent> for KeyEvent {
    fn from(value: WinitKeyEvent) -> Self {
        Self {
            physical_key: value.physical_key,
            logical_key: value.logical_key,
            location: value.location,
            state: value.state,
            text: value.text,
            repeat: value.repeat,
        }
    }
}
