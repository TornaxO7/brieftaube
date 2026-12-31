use bon::Builder;

#[derive(Builder, Debug)]
pub struct Comparator<P: ComparatorProperty> {
    property: P,
    is_ascending: Option<bool>,
    collation: Option<String>,
}

pub trait ComparatorProperty {}
