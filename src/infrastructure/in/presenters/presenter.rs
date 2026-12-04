use application::{dto::dto::Dto, interfaces::r#in::presenter_core::Presenter as PresenterCore};

use crate::r#in::{output::output::Output, presenters::errors::presenter_error::PresenterError};

pub trait Presenter<D: Dto, O: Output>: PresenterCore<D> {
    /// Getter for the presenter output
    fn get_output(&self) -> Result<O, PresenterError>;
}
