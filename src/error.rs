use std::fmt;

/// Typed errors returned for key YouTube Music failure modes.
///
/// Other failures may still be wrapped in `anyhow::Error`.
#[derive(Clone, Debug)]
pub enum Error {
    /// The request needs a signed-in account.
    AuthRequired { action: String },
    /// YouTube refused the request (403/429/captcha/sorry/rate limit).
    RateLimited { endpoint: String, status: u16 },
    /// The YouTube Music API returned an error response.
    Api {
        endpoint: String,
        status: u16,
        message: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AuthRequired { action } => write!(f, "{action} needs a signed-in account"),
            Self::RateLimited { endpoint, status } => {
                write!(f, "{endpoint} was rate-limited or blocked ({status})")
            }
            Self::Api {
                endpoint,
                status,
                message,
            } => write!(f, "{endpoint} failed ({status}): {message}"),
        }
    }
}

impl std::error::Error for Error {}
