fn main() {
    // Seraphine talks to the League client through its local API, whose
    // lockfile and credentials live next to the client install. When the
    // client is started elevated (the common WeGame setup) a standard user
    // process cannot read them, and the app can never connect.
    //
    // Requesting administrator rights in the PE manifest lets Windows perform
    // the elevation itself while the process is created: one UAC prompt at
    // launch, no second process, no shell helpers, and the single-instance
    // plugin keeps working unchanged.
    //
    // Keep the rest identical to Tauri's default manifest (Common-Controls v6).
    const MANIFEST: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity
    type="win32"
    name="Seraphine.Rust"
    version="1.0.0.0"
    processorArchitecture="amd64"
  />
  <dependency>
    <dependentAssembly>
      <assemblyIdentity
        type="win32"
        name="Microsoft.Windows.Common-Controls"
        version="6.0.0.0"
        processorArchitecture="*"
        publicKeyToken="6595b64144ccf1df"
        language="*"
      />
    </dependentAssembly>
  </dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="requireAdministrator" uiAccess="false" />
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#;

    // tauri-winres writes a string-based manifest whose resource content starts
    // with a leading space before the XML declaration (` " <?xml ... "`), which
    // Windows rejects as an invalid manifest and then ignores the requested
    // execution level. Write the manifest to a file and reference it as a raw
    // resource instead so the resource bytes start exactly at `<?xml`.
    let manifest_path = std::path::Path::new(&std::env::var("OUT_DIR").expect("OUT_DIR"))
        .join("seraphine-app.manifest");
    std::fs::write(&manifest_path, MANIFEST).expect("write manifest");
    let raw_resource = format!(
        "1 24 \"{}\"",
        manifest_path.to_string_lossy().replace('\\', "\\\\")
    );
    let windows = tauri_build::WindowsAttributes::new_without_app_manifest()
        .append_rc_content(raw_resource);
    tauri_build::try_build(
        tauri_build::Attributes::new().windows_attributes(windows),
    )
    .expect("tauri-build failed");
}
