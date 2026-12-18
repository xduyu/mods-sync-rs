# SyncRust — Minecraft Mod Synchronizer

A lightweight CLI utility written in Rust that synchronizes Minecraft mods and configuration files across clients using a remote or local JSON manifest.

## Features

- **Online & Offline modes**: fetches the latest mod manifest from a remote URL if one is configured, otherwise falls back to a local config file on disk.
- **Smart sync**: compares the contents of the local `mods/` directory against the manifest and downloads only the missing files.
- **Zero runtime dependencies**: compiles into a single standalone binary, so nothing needs to be installed on the client machine.

## Configuration (`.env`)

Create a `.env` file in the project root (next to the executable or `Cargo.toml`):

```env
JSON_MODS_SAVE_PATH=configs/config_mods.json
URL_DOWNLOAD_JSON=https://your-host.example/config_mods.json
```

| Variable              | Default                    | Description                                                                  |
|-----------------------|----------------------------|------------------------------------------------------------------------------|
| `JSON_MODS_SAVE_PATH` | `configs/config_mods.json` | Local path (including the filename) where the manifest is saved and read from. |
| `URL_DOWNLOAD_JSON`   | *(none, optional)*         | Direct link to the raw JSON manifest.                                        |

### Important Notes

1. **Offline mode by default.** If `URL_DOWNLOAD_JSON` is omitted or empty, the app skips the download and reads the manifest directly from `JSON_MODS_SAVE_PATH` on your PC.
2. **Include the filename.** `JSON_MODS_SAVE_PATH` must point to a file (e.g. `configs/config_mods.json`), not just a directory, otherwise writing the file will fail.
3. **GitHub links.** When hosting the manifest on GitHub, always use the Raw file URL (`raw.githubusercontent.com/...`) instead of the standard `/blob/` page URL, and make sure the repository is public.
4. **Never name a variable `PATH`.** `PATH` is reserved by the OS. Always use `JSON_MODS_SAVE_PATH`.

## Manifest Format (`config_mods.json`)

```json
{
  "files": [
    "example-mod-1.0.jar",
    "another-mod-2.3.jar"
  ],
  "files_links": [
    "https://your-host.example/mods/example-mod-1.0.jar",
    "https://your-host.example/mods/another-mod-2.3.jar"
  ]
}
```

> **Note:** `files` and `files_links` must match by index and length.

## Build & Run

### Development

```bash
cargo run
```

### Release Binary (for sharing with friends)

```bash
cargo build --release
```

The standalone executable will be located at:

- Windows: `target/release/proj1.exe`
- Linux / macOS: `target/release/proj1`
