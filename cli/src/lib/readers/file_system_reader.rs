//! Upstream source: `../nest-cli/lib/readers/file-system.reader.ts`.

pub type FileSystemReader = super::FileSystemReader;

pub fn new(directory: impl Into<std::path::PathBuf>) -> FileSystemReader {
    super::FileSystemReader::new(directory)
}
