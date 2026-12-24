//! Embeds the application icon and version info into the Windows executable.
fn main() {
    #[cfg(target_os = "windows")]
    {
        embed_resource::compile("resources.rc", embed_resource::NONE)
            .manifest_required()
            .expect("embed resources");
    }
}
