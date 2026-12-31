#[derive(Debug)]
pub struct Comparator<P: ComparatorProperty> {
    pub property: P,
    pub is_ascending: bool,
    pub collation: String,
}

pub trait ComparatorProperty {}
