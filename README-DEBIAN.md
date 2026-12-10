# PlanCrawler for Debian 13 (x86_64)

This is a portable native Linux build of PlanCrawler. Archive filenames include the workspace version (for example, `v0.1.0`); use the version shown on the current workflow artifact. It was compiled on Ubuntu 24.04
to keep its glibc baseline compatible with Debian 13 (Trixie).

## Runtime requirements

- Debian 13, 64-bit x86_64
- A graphical desktop session (X11 or Wayland)
- Standard X11/Wayland, XKB, and OpenGL runtime libraries

If the application reports a missing shared library, install the corresponding Debian
runtime package. The included `runtime-dependencies.txt` file in the workflow artifact
lists the shared libraries resolved on the build runner.

## Install and run

1. Download `PlanCrawler-Debian13-x86_64-v0.1.0.tar.gz` from the **PlanCrawler-Debian13-x86_64-v0.1.0**
   artifact in the latest successful [Debian Linux build](https://github.com/maizesclanker/PlanCrawler/actions/workflows/linux-build.yml).
2. Extract it:
   ```sh
   tar -xzf PlanCrawler-Debian13-x86_64-v0.1.0.tar.gz
   cd PlanCrawler
   ```
3. Run:
   ```sh
   ./run-plancrawler.sh
   ```

The launcher loads the bundled PDFium library automatically. Keep the `lib` directory
beside the executable. No Rust toolchain is required.

## Notes

- This is an unsigned development build, not a Debian package or installer.
- The build targets x86_64 PCs. ARM devices need a separate build.
- PDFium is bundled for PDF rendering; the rest of the desktop runtime uses Debian's
  system libraries.

The bundled PDFium runtime is pinned to PDFium 8125 to match the exact `pdfium-render 0.9.6` binding configuration. Keep the included `lib/libpdfium.so` with the application; do not replace it with an arbitrary newer build.
