//! The preview extension's executable (`VectorZPreview.appex`): the Space-bar preview of native
//! files. A stub on systems other than macOS.
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "macos")]
    {
        vectorz_ql::mac::run(vectorz_ql::mac::Extension::Preview)
    }
    #[cfg(not(target_os = "macos"))]
    {
        vectorz_ql::not_macos("vectorz-ql-preview")
    }
}
