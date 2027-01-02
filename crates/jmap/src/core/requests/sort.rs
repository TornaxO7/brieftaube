use bon::Builder;
use serde::Serialize;
use serde_json::json;

use crate::core::datatype::DataTypeProperty;

#[derive(Builder, Debug)]
pub struct Comparator<P: DataTypeProperty> {
    property: P,
    is_ascending: Option<bool>,
    collation: Option<String>,
}

impl<P: DataTypeProperty> Serialize for Comparator<P> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut map = serde_json::Map::new();

        map.insert("property".into(), json!(self.property.name()));

        if let Some(is_ascending) = self.is_ascending {
            map.insert("isAscending".into(), json!(is_ascending));
        }

        if let Some(collation) = &self.collation {
            map.insert("collation".into(), json!(collation));
        }

        map.serialize(serializer)
    }
}
