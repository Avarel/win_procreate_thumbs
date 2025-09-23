/// Macro to wrap FFI functions with panic protection.
/// This eliminates the boilerplate code for catch_unwind and error handling.
#[macro_export]
macro_rules! ffi_guard {
    // For functions that return Result<T>
    (Result<$ret_type:ty>, $body:expr) => {{
        use std::panic::{catch_unwind, AssertUnwindSafe};
        use windows::Win32::Foundation::{E_FAIL};
        let result = catch_unwind(AssertUnwindSafe(|| $body));
        match result {
            Ok(Ok(value)) => Ok(value),
            Ok(Err(e)) => Err(e),
            Err(_) => {
                //log_message("A PANIC occurred in FFI function.");
                Err(E_FAIL.into())
            }
        }
    }};

    // For functions that return HRESULT directly
    (HRESULT, $body:expr) => {{
        use std::panic::{catch_unwind, AssertUnwindSafe};
        use windows::Win32::Foundation::{E_FAIL};
        let result = catch_unwind(AssertUnwindSafe(|| $body));
        match result {
            Ok(hr) => hr,
            Err(_) => {
                //log_message("A PANIC occurred in FFI function.");
                E_FAIL
            }
        }
    }};

    // For functions that return BOOL
    (BOOL, $body:expr) => {{
        use std::panic::{catch_unwind, AssertUnwindSafe};
        let result = catch_unwind(AssertUnwindSafe(|| $body));
        match result {
            Ok(success) => success.into(),
            Err(_) => {
                //log_message("A PANIC occurred in FFI function.");
                false.into()
            }
        }
    }};
}
