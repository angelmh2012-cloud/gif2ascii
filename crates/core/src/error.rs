use std::fmt;

#[derive(Debug)]
pub enum Error {
    Decode(String),
    Encode(String),
    Invalid(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Decode(m) => write!(f, "cannot decode GIF: {m}"),
            Error::Encode(m) => write!(f, "cannot encode GIF: {m}"),
            Error::Invalid(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<gif::DecodingError> for Error {
    fn from(e: gif::DecodingError) -> Self {
        Error::Decode(e.to_string())
    }
}

impl From<gif::EncodingError> for Error {
    fn from(e: gif::EncodingError) -> Self {
        Error::Encode(e.to_string())
    }
}
