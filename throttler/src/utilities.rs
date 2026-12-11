//! Port map for upstream `src/utilities.ts`.

pub const fn seconds(howMany: u64) -> u64 {
    howMany * 1000
}

pub const fn minutes(howMany: u64) -> u64 {
    60 * howMany * seconds(1)
}

pub const fn hours(howMany: u64) -> u64 {
    60 * howMany * minutes(1)
}

pub const fn days(howMany: u64) -> u64 {
    24 * howMany * hours(1)
}

pub const fn weeks(howMany: u64) -> u64 {
    7 * howMany * days(1)
}
