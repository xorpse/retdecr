use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use cxx::UniquePtr;

static RETDEC_LOCK: Mutex<()> = Mutex::new(());

mod bridge;
mod error;

pub use crate::error::FfiError;
pub use crate::error::RetDecError;

const DEFAULT_CONFIG_PATH: &str = env!("RETDECR_DEFAULT_CONFIG");
const DEFAULT_SUPPORT_DIR: &str = env!("RETDECR_SUPPORT_DIR");

pub struct RetDec {
    inner: UniquePtr<bridge::RetDec>,
    _marker: PhantomData<*const ()>,
}

#[derive(Default)]
pub struct RetDecBuilder {
    support_dir: Option<PathBuf>,
    config_path: Option<PathBuf>,
}

impl RetDecBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn support_dir(&self) -> Option<&Path> {
        self.support_dir.as_deref()
    }

    pub fn set_support_dir(&mut self, path: impl AsRef<Path>) {
        self.support_dir = Some(path.as_ref().to_path_buf());
    }

    pub fn with_support_dir(mut self, path: impl AsRef<Path>) -> Self {
        self.set_support_dir(path);
        self
    }

    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }

    pub fn set_config_path(&mut self, path: impl AsRef<Path>) {
        self.config_path = Some(path.as_ref().to_path_buf());
    }

    pub fn with_config_path(mut self, path: impl AsRef<Path>) -> Self {
        self.set_config_path(path);
        self
    }

    pub fn build(self, binary: impl AsRef<Path>) -> Result<RetDec, RetDecError> {
        let binary = binary.as_ref();
        let binary_path = binary.display().to_string();
        let support_path = self
            .support_dir
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| DEFAULT_SUPPORT_DIR.to_owned());

        let config_path = self
            .config_path
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| DEFAULT_CONFIG_PATH.to_owned());

        let inner = bridge::new_decompiler(&binary_path, &support_path, &config_path)
            .map_err(|exception| RetDecError::open(binary, exception))?;

        Ok(RetDec {
            inner,
            _marker: PhantomData,
        })
    }
}

impl RetDec {
    pub fn new(binary: impl AsRef<Path>) -> Result<Self, RetDecError> {
        RetDecBuilder::default().build(binary)
    }

    pub fn decompile_function(&mut self, addr: u64) -> Result<String, RetDecError> {
        let _guard = RETDEC_LOCK.lock().expect("lock poisoned");
        self.inner
            .pin_mut()
            .decompile_function(addr)
            .map_err(|exception| RetDecError::decompile(addr, exception))
    }
}
