//! Cargo runs this small program before it compiles the app.
//! We use it to put the icon inside the .exe file.

fn main() {
    // Only run this again when one of these files changes.
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    // On other systems than Windows, this does nothing.
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_optional()
        // `unwrap` stops the build with an error message if something went wrong.
        .unwrap();
}
