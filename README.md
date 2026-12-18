SyncRust — Minecraft Mod Synchronizer

A lightweight CLI utility written in Rust to synchronize Minecraft mods and configuration files across clients using a remote or local JSON manifest.

Features

• Online & Offline Modes: Fetches the latest mod manifest from a remote URL if configured, or seamlessly falls back to a local config file on disk.
• Smart Sync: Compares local mods/ directory contents against the manifest and downloads only missing files.
• Zero External Runtime: Compiles into a single standalone binary with no dependencies required on the client machine.

Configuration (.env)

Create a .env file in the project root (next to the executable or Cargo.toml):
env
JSON_MODS_SAVE_PATH=configs/config_mods.json
URL_DOWNLOAD_JSON=https://your-host.example/config_mods.json

Environment Variables & Behavior Tricks


Variable	Default	Description
JSON_MODS_SAVE_PATH
	configs/config_mods.json	Local path (including filename) where the manifest is saved and read from.
URL_DOWNLOAD_JSON
	None (Optional)	Direct link to the raw JSON manifest.

Important Nuances:
1. Offline Mode by Default: If URL_DOWNLOAD_JSON is omitted or left empty, the app skips downloading and reads the manifest directly from JSON_MODS_SAVE_PATH on your PC.
2. Include the Filename: JSON_MODS_SAVE_PATH must point to a file (e.g., configs/config_mods.json), not just a directory—otherwise file writing will fail.
3. GitHub Links: When hosting your manifest on GitHub, always use the Raw file URL (raw.githubusercontent.com/...) rather than the standard /blob/ page URL, and ensure the repository is public.
4. Never Name a Variable PATH: PATH is reserved by the OS. Always use JSON_MODS_SAVE_PATH.

Manifest Format (config_mods.json)

json
{
  "files_links": [
    "https://cdn.modrinth.com/data/.../fabric-api.jar",
    "https://cdn.modrinth.com/data/.../sodium.jar"
  ],
  "files": [
    "fabric-api.jar",
    "sodium.jar"
  ]
}
Note: files and files_links must match by index and length.

Build & Run


Development

bash
cargo run

Release Binary (for sharing with friends)

bash
cargo build --release
The standalone executable will be located at target/release/proj1.exe (Windows) or target/release/proj1 (Linux/macOS).
