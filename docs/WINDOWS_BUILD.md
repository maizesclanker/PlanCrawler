# Windows build and packaging

## Automated test package

The .github/workflows/windows-build.yml workflow builds the desktop app on a Windows x64 GitHub Actions runner and publishes a versioned ZIP artifact named `PlanCrawler-Windows-x64-vX.Y.Z.zip`, with the version read from the workspace Cargo.toml.

The workflow:
1. Checks out the current main branch.
2. Installs the stable Rust toolchain.
3. Builds plancrawler-desktop in release mode.
4. Downloads the x64 PDFium runtime archive from the official pdfium-binaries release channel.
5. Copies pdfium.dll beside the renamed PlanCrawler.exe.
6. Adds README-WINDOWS.md and the repository license, then uploads the ZIP as a 30-day Actions artifact.

PDFium is a separate native runtime rather than a library embedded by pdfium-render; placing its DLL beside the executable is the runtime binding strategy used by the app. See the [pdfium-render binding documentation](https://docs.rs/pdfium-render/latest/pdfium_render/).

## Obtain the artifact

Open [Actions → Build Windows Desktop](https://github.com/maizesclanker/PlanCrawler/actions/workflows/windows-build.yml), select the latest successful run for main, and download the versioned PlanCrawler-Windows-x64-vX.Y.Z artifact.

Artifacts are temporary CI outputs and are retained for 30 days. They are not versioned GitHub Releases.

## Local Windows build

Install Rust through [rustup](https://rustup.rs/), clone the repository, obtain the matching x64 PDFium runtime from [pdfium-binaries](https://github.com/bblanchon/pdfium-binaries/releases), and place pdfium.dll beside the executable after building:

~~~powershell
git clone https://github.com/maizesclanker/PlanCrawler.git
cd PlanCrawler
cargo build --release -p plancrawler-desktop
Copy-Item .\path\to\pdfium.dll .\target\release\pdfium.dll
.\target\release\plancrawler-desktop.exe
~~~

For an end-user package, include both the executable and PDFium DLL in the same directory.

## Build characteristics

- Target: x86_64-pc-windows-msvc.
- Configuration: release.
- Package: portable ZIP, no installer.
- PDFium: x64 dynamic library bundled beside the app.
- CI artifact retention: 30 days.
- The ZIP is not code-signed; Windows SmartScreen may show an unknown-publisher warning.

