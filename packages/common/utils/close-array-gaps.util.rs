pub fn withoutArrayGaps<T>(array: impl IntoIterator<Item = Option<T>>) -> Vec<T> {
    array.into_iter().flatten().collect()
}
