fn main() {
    println!("cargo:rerun-if-changed=Assets/AppIcon.ico");
    println!("cargo:rerun-if-changed=Assets/icon.png");
    println!("cargo:rerun-if-changed=Assets/rutracker_switch_index.json.gz");
    println!("cargo:rerun-if-changed=Assets/Screenshots/01_Queue_Converter.png");
    println!("cargo:rerun-if-changed=Assets/Screenshots/02_Inspector_RomFS.png");
    println!("cargo:rerun-if-changed=Assets/Screenshots/03_RuTracker_Forwarder.png");
    println!("cargo:rerun-if-changed=Assets/Screenshots/04_TitleDB_Catalog.png");
    println!("cargo:rerun-if-changed=Assets/Screenshots/05_Settings_Keys.png");
    println!("cargo:rerun-if-changed=ui/index.html");
    println!("cargo:rerun-if-changed=ui/styles.css");
    println!("cargo:rerun-if-changed=ui/storm_prism.css");
    println!("cargo:rerun-if-changed=ui/storm_prism_runtime.js");
    println!("cargo:rerun-if-changed=ui/icons.js");
    println!("cargo:rerun-if-changed=ui/i18n.js");
    println!("cargo:rerun-if-changed=ui/guide.js");
    println!("cargo:rerun-if-changed=ui/app.js");
    println!("cargo:rerun-if-changed=ui/modals.js");
    println!("cargo:rerun-if-changed=build.rs");

    #[cfg(target_os = "windows")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let pkg_ver = env!("CARGO_PKG_VERSION");
        let win_ver = format!("{pkg_ver}.0");
        let mut res = winres::WindowsResource::new();
        res.set_icon("Assets/AppIcon.ico");
        res.set("ProductName", "STORM SWITCH BOX");
        res.set("FileDescription", "STORM SWITCH BOX");
        res.set("CompanyName", "STORM TEAM");
        res.set("ProductVersion", pkg_ver);
        res.set("FileVersion", &win_ver);
        res.set("OriginalFilename", "STORM SWITCH BOX.exe");
        let manifest = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="{win_ver}" processorArchitecture="*" name="STORM.SWITCH.BOX.App" type="win32"/>
  <description>STORM SWITCH BOX</description>
  <dependency>
    <dependentAssembly>
      <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
    </dependentAssembly>
  </dependency>
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <ws2:longPathAware xmlns:ws2="http://schemas.microsoft.com/SMI/2016/WindowsSettings">true</ws2:longPathAware>
    </windowsSettings>
  </application>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>"#
        );
        res.set_manifest(&manifest);
        res.compile().expect("Failed to compile Windows resources");
    }
}
