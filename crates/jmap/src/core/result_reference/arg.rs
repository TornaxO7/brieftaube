use super::ResultReference;

pub enum Arg<T> {
    Value(T),
    Ref(ResultReference<T>),
}

impl<T> From<T> for Arg<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}

impl<T> From<ResultReference<T>> for Arg<T> {
    fn from(reference: ResultReference<T>) -> Self {
        Self::Ref(reference)
    }
}
