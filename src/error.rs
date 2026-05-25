use std::path::PathBuf;

use cxx::Exception;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{message}")]
pub struct FfiError {
    message: String,
}

impl FfiError {
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl From<Exception> for FfiError {
    fn from(value: Exception) -> Self {
        Self {
            message: value.what().to_owned(),
        }
    }
}

#[derive(Debug, Error)]
pub enum RetDecError {
    #[error("failed to decompile function at {addr:#x}: {source}")]
    Decompile {
        addr: u64,
        #[source]
        source: FfiError,
    },
    #[error("failed to load binary at {}: {source}", path.display())]
    Open {
        path: PathBuf,
        #[source]
        source: FfiError,
    },
}

impl RetDecError {
    pub(crate) fn open(path: impl Into<PathBuf>, source: Exception) -> Self {
        Self::Open {
            path: path.into(),
            source: source.into(),
        }
    }

    pub(crate) fn decompile(addr: u64, source: Exception) -> Self {
        Self::Decompile {
            addr,
            source: source.into(),
        }
    }
}
