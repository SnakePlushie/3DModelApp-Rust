#[cfg(test)]
use mockall::automock;

use crate::dto::dto::Dto;

#[cfg_attr(test, automock)]
pub trait Presenter<T: Dto> {
    /// Present the given dto data
    fn present(&mut self, dto: T);
}
