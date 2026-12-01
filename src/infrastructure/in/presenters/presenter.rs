use application::interfaces::r#in::presenter_core::Presenter as PresenterCore;

use crate::r#in::presenters::errors::presenter_error::PresenterError;

pub trait Presenter<T, U>: PresenterCore<T> {
    fn get_output(&self) -> Result<U, PresenterError>;
}
