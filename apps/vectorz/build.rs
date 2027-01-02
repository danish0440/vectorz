//! Windows only: embed the app icon and version info (VERSIONINFO) into `vectorz.exe` and set the
//! stack of its first thread. Everywhere, fix the build's channel and the version it reports.
//!
//! `VECTORZ_BUILD_CHANNEL=nightly-v1` makes a Nightly build and needs an exact feed identity in
//! `VECTORZ_VERSION` (the shared nightly workflow's name) or `VECTORZ_OVERRIDE_VERSION` (what
//! this app's own packaging passes to cargo): `X.Y.Z-nightly.YYYYMMDD.<run>.<attempt>.g<sha12>`. Unset,
//! empty or `stable` means the stable build; anything else is an error.
//!
//! On non-Windows targets the resource half does nothing. A missing resource compiler is a warning, so
//! a cross-compile from macOS or Linux still links, unless `VECTORZ_REQUIRE_WINRES=1` turns it into
//! an error (for release and nightly builds).

#[path = "src/build_channel.rs"]
mod build_channel;
mod windows_stack;

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=windows_stack.rs");
    println!("cargo:rustc-check-cfg=cfg(vectorz_nightly_v1)");
    for name in build_channel::VARIABLES {
        println!("cargo:rerun-if-env-changed={name}");
    }
    let (nightly, built_version) = build_channel::built_version(|name| std::env::var(name))?;
    if nightly {
        println!("cargo:rustc-cfg=vectorz_nightly_v1");
    }
    println!("cargo:rustc-env=VECTORZ_BUILT_VERSION={built_version}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return Ok(());
    }
    windows_stack::reserve();
    println!("cargo:rerun-if-changed=../../assets/app-icon/vectorz.ico");
    println!("cargo:rerun-if-changed=../../assets/app-icon/vectorz-nightly.ico");
    println!("cargo:rerun-if-env-changed=VECTORZ_REQUIRE_WINRES");
    let mut res = winresource::WindowsResource::new();
    res.set_icon(build_channel::windows_icon_path(nightly))
        .set("ProductName", if nightly { "VectorZ Nightly" } else { "VectorZ" })
        .set("FileDescription", if nightly { "VectorZ Nightly vector illustration editor" } else { "VectorZ vector illustration editor" })
        .set("CompanyName", "Learning Machines LLC")
        .set("LegalCopyright", "Copyright (c) the VectorCraft authors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "vectorz.exe")
        .set("InternalName", "vectorz");
    if nightly {
        // The Launcher verifies the PE ProductVersion against the exact feed identity, not FileVersion.
        res.set("ProductVersion", &built_version);
    }
    if let Err(e) = res.compile() {
        if std::env::var_os("VECTORZ_REQUIRE_WINRES").is_some() {
            return Err(format!("embedding Windows resources failed: {e}"));
        }
        println!("cargo:warning=vectorz.exe built without icon/version resources: {e}");
    }
    Ok(())
}
