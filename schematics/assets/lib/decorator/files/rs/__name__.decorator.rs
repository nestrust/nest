pub fn <%= snake(name) %>_metadata(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| value.to_string()).collect()
}
