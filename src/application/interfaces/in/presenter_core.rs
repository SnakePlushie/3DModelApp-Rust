#[cfg(test)]
use mockall::automock;

use crate::dto::dto::Dto;

#[cfg_attr(test, automock)]
pub trait Presenter<T: Dto> {
    fn present(&mut self, dto: T);
}
