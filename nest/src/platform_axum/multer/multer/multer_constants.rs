//! Port path for upstream `packages/platform-express/multer/multer/multer.constants.ts`.

pub const MULTER_LIMIT_PART_COUNT: &str = "Too many parts";
pub const MULTER_LIMIT_FILE_SIZE: &str = "File too large";
pub const MULTER_LIMIT_FILE_COUNT: &str = "Too many files";
pub const MULTER_LIMIT_FIELD_KEY: &str = "Field name too long";
pub const MULTER_LIMIT_FIELD_VALUE: &str = "Field value too long";
pub const MULTER_LIMIT_FIELD_COUNT: &str = "Too many fields";
pub const MULTER_LIMIT_UNEXPECTED_FILE: &str = "Unexpected field";
pub const MULTER_MISSING_FIELD_NAME: &str = "Field name missing";

pub const BUSBOY_MULTIPART_BOUNDARY_NOT_FOUND: &str = "Multipart: Boundary not found";
pub const BUSBOY_MULTIPART_MALFORMED_PART_HEADER: &str = "Malformed part header";
pub const BUSBOY_MULTIPART_UNEXPECTED_END_OF_FORM: &str = "Unexpected end of form";
pub const BUSBOY_MULTIPART_UNEXPECTED_END_OF_FILE: &str = "Unexpected end of file";
