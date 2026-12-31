//! Windows only: the stack of the first thread.

#[path = "../vectorz/windows_stack.rs"]
mod windows_stack;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../vectorz/windows_stack.rs");
    windows_stack::reserve();
}
