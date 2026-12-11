use std::marker::PhantomData;

pub type CommandResult<C> = <C as HasCommandResult>::Result;

pub trait HasCommandResult {
    type Result;
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Command<R> {
    result: PhantomData<fn() -> R>,
}

impl<R> Command<R> {
    pub const fn new() -> Self {
        Self {
            result: PhantomData,
        }
    }
}

impl<R> HasCommandResult for Command<R> {
    type Result = R;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_result_extracts_marker_result_type() {
        fn assert_result_type(_: CommandResult<Command<String>>) {}

        assert_result_type(String::new());
    }
}
