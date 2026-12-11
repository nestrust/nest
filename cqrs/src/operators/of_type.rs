use std::any::Any;

pub fn is_type<T>(value: &dyn Any) -> bool
where
    T: Any,
{
    value.is::<T>()
}

pub fn of_type<T, I>(values: I) -> impl Iterator<Item = T>
where
    T: Any + Send + Sync,
    I: IntoIterator<Item = Box<dyn Any + Send + Sync>>,
{
    values
        .into_iter()
        .filter_map(|value| value.downcast::<T>().ok().map(|typed_value| *typed_value))
}

pub fn of_type_ref<'a, T, I>(values: I) -> impl Iterator<Item = &'a T>
where
    T: Any,
    I: IntoIterator<Item = &'a dyn Any>,
{
    values
        .into_iter()
        .filter_map(|value| value.downcast_ref::<T>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct EventA {
        id: usize,
    }

    #[derive(Debug, PartialEq, Eq)]
    struct EventB;

    #[test]
    fn filters_boxed_values_by_concrete_type() {
        let events: Vec<Box<dyn Any + Send + Sync>> = vec![
            Box::new(EventB),
            Box::new(EventA { id: 1 }),
            Box::new("not an event"),
            Box::new(EventA { id: 2 }),
        ];

        let output: Vec<EventA> = of_type::<EventA, _>(events).collect();

        assert_eq!(output, vec![EventA { id: 1 }, EventA { id: 2 }]);
    }

    #[test]
    fn filters_references_by_concrete_type() {
        let a = EventA { id: 7 };
        let b = EventB;
        let values: Vec<&dyn Any> = vec![&b, &a];

        let output: Vec<&EventA> = of_type_ref::<EventA, _>(values).collect();

        assert_eq!(output, vec![&a]);
    }
}
