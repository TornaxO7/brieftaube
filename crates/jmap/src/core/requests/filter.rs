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

impl<Condition: QueryFilterCondition + 'static> From<Condition> for QueryFilter {
    fn from(condition: Condition) -> Self {
        Self::Condition(Box::new(condition))
    }
}

pub trait QueryFilterCondition: std::fmt::Debug {}
