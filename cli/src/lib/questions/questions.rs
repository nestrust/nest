//! Upstream source: `../nest-cli/lib/questions/questions.ts`.

pub type Question = super::Question;
pub type QuestionKind = super::QuestionKind;

pub fn generate_input(name: impl Into<String>, message: impl Into<String>) -> Question {
    super::generate_input(name, message)
}

pub fn generate_select(name: impl Into<String>) -> Question {
    super::generate_select(name)
}
