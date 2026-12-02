#[cfg(test)]
use mockall::automock;

#[cfg_attr(test, automock)]
pub trait Presenter<T> {
    fn present(&mut self, dto: T);
}
