#[cxx::bridge(namespace = "retdec_bridge")]
mod ffi {
    unsafe extern "C++" {
        include!("retdec_bridge.h");

        type RetDec;

        fn new_decompiler(
            input_path: &str,
            support_dir: &str,
            config_path: &str,
        ) -> Result<UniquePtr<RetDec>>;

        fn decompile_function(self: Pin<&mut RetDec>, addr: u64) -> Result<String>;
    }
}

pub(crate) use ffi::*;
