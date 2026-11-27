# SigmaOS-onlyoffice

OnlyOffice Document Server integration and editor session builder in Rust for SigmaOS.

## Features

- Document type inference (`word`, `cell`, `slide`) from file extensions
- Document key validation (alphanumeric, `-`, `_`, max 128 chars)
- Document Server editor configuration JSON builder

## Usage

```bash
cargo run -- editor-config report.docx
cargo test
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **office** repositories:

- [SigmaOS-libreoffice](../SigmaOS-libreoffice/README.md) — LibreOffice integration and file format conversion CLI in Rust
