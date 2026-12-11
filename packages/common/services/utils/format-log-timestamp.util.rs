pub fn formatLogTimestamp() -> String {
    chrono::Local::now().format("%x, %X").to_string()
}
