use serde::Serialize;
use serde_json::json;

#[derive(Debug)]
pub enum QueryFilter {
    And(Vec<Box<Self>>),
    Or(Vec<Box<Self>>),
    Not(Vec<Box<Self>>),

    Condition(Box<dyn QueryFilterCondition>),
}

impl QueryFilter {
    pub fn and<Filter>(filters: Filter) -> Self
    where
        Filter: IntoIterator<Item = Self>,
    {
        Self::And(filters.into_iter().map(|filter| Box::new(filter)).collect())
    }

    pub fn or<Filter>(filters: Filter) -> Self
    where
        Filter: IntoIterator<Item = Self>,
    {
        Self::Or(filters.into_iter().map(|filter| Box::new(filter)).collect())
    }

    pub fn not<Filter>(filters: Filter) -> Self
    where
        Filter: IntoIterator<Item = Self>,
    {
        Self::Not(filters.into_iter().map(|filter| Box::new(filter)).collect())
    }
}

impl From<&QueryFilter> for serde_json::Value {
    fn from(filter: &QueryFilter) -> Self {
        fn operator(name: &str, conditions: &[Box<QueryFilter>]) -> serde_json::Value {
            json!({
                "operator": name,
                "conditions": conditions
                    .iter()
                    .map(|condition| serde_json::Value::from(condition.as_ref()))
                    .collect::<Vec<_>>(),
            })
        }

        match filter {
            QueryFilter::And(conditions) => operator("AND", conditions),
            QueryFilter::Or(conditions) => operator("OR", conditions),
            QueryFilter::Not(conditions) => operator("NOT", conditions),
            QueryFilter::Condition(conditions) => conditions.to_value(),
        }
    }
}

impl Serialize for QueryFilter {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serde_json::Value::from(self).serialize(serializer)
    }
}

impl<Condition: QueryFilterCondition + 'static> From<Condition> for QueryFilter {
    fn from(condition: Condition) -> Self {
        Self::Condition(Box::new(condition))
    }
}

pub trait QueryFilterCondition: std::fmt::Debug {
    fn to_value(&self) -> serde_json::Value;
}
