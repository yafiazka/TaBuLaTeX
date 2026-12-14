## Download

| System | File |
|---|---|
| macOS, Apple Silicon (M1 and later) | `TaBuLaTeX_<version>_macos-apple-silicon.dmg` |
| macOS, Intel | `TaBuLaTeX_<version>_macos-intel.dmg` |
| Windows 10/11 (recommended) | `TaBuLaTeX_<version>_windows-x64-setup.exe` |
| Windows 10/11 (for IT / labs) | `TaBuLaTeX_<version>_windows-x64.msi` |

Requires macOS 13 (Ventura) or later, or Windows 10/11. No TeX installation is needed. The first Compile downloads the LaTeX packages it uses, so it needs an internet connection.

## First launch (the app is not code-signed yet)

**macOS**: open the `.dmg` and drag TaBuLaTeX to Applications. On first launch macOS says it "cannot verify the developer". Open **System Settings → Privacy & Security** and click **Open Anyway**, then **Open**. If macOS says the app "is damaged", run this once in Terminal:

```
xattr -dr com.apple.quarantine /Applications/TaBuLaTeX.app
```

**Windows**: SmartScreen may show "Windows protected your PC". Click **More info → Run anyway**.

## Changes

<!-- Fill in before publishing -->
