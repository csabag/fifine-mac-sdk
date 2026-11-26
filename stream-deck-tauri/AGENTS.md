# Repository Guidelines

## Project Structure & Module Organization
- `src/` contains the React interface (`App.tsx`, `UsbDetector.tsx`, `FifineTester.tsx`) plus styles in `App.css`.
- `src-tauri/src/` hosts the Rust backend (`main.rs`, `usb_detect`, `fifine`) that exposes Tauri commands for command execution, USB enumeration, and Fifine control.
- `tools/init-tester/` now owns every reverse-engineering binary, including the long-lived `fifine-daemon` (`cargo run --release --bin fifine-daemon`) that arbitrates HID access for macOS.
- `public/` carries static assets for Vite, `dist/` is generated output, and the analysis docs capture the USB research trail.

## Build, Test, and Development Commands
- `npm install` — installs React/Tauri dependencies.
- `npm run dev` — launches Vite so you can iterate on the web UI quickly.
- `npm run tauri dev` — starts the full desktop app with hot reload for both Rust and React; preferred during feature work.
- `npm run build` — runs `tsc` type-checking and bundles the frontend for inclusion in Tauri builds.
- `npm run preview` — serves the production bundle for smoke-testing layout changes without compiling Rust.
- `npm run tauri build` — produces signed desktop binaries via the Tauri CLI.

## Coding Style & Naming Conventions
- Use TypeScript with 2-space indentation, hooks-based components, and explicit interfaces/unions as shown in `src/App.tsx`.
- PascalCase React components, camelCase props/functions, SCREAMING_SNAKE_CASE only for const enums; keep CSS tokens in `App.css` when possible.
- Rust modules stay snake_case, and every callable command requires `#[tauri::command]` plus clear error propagation via `Result`.
- Run `npm run build` (tsc) and `cargo fmt` before committing; keep files ASCII-only and sorted imports.

## Testing Guidelines
- No automated suite yet; follow `TESTING-GUIDE.md` for hands-on USB + Fifine flows after running `npm run tauri dev`.
- Exercise the Virtual, USB, and Fifine tabs, verify command execution logs, and confirm edits persist by inspecting the platform-specific `deck_config.json` path.
- Capture terminal/devtools output and USB traces when experimenting with new HID sequences, and summarize findings in the protocol docs.

## Commit & Pull Request Guidelines
- With no prior history, adopt imperative, present-tense commit subjects (e.g., `Add Fifine monitor view`) and describe the why in the body.
- Reference issues or research notes, list the commands/tests executed, and attach screenshots/gifs for UI-affecting work or hex dumps for USB experiments.
- Keep PRs focused, include reproduction steps plus rollback considerations, and ensure config/schema changes ship with migration notes.

## Security & Configuration Tips
- `save_config` writes to `~/Library/Application Support/stream-deck/deck_config.json` (macOS) or the analogous Linux/Windows paths; never commit real configs.
- Treat `execute_command` additions carefully—sanitize inputs and avoid defaulting to privileged shells.
- USB traces and analysis logs can expose device IDs; store raw captures in ignored paths (e.g., `tools/captures/`) and document sanitized summaries in the markdown reports.
- Fifine D6 HID Note: usage `0x0001` (CRT/BAT image pipe) and usage `0x0002` (ACK event pipe) **cannot be open simultaneously** on macOS—alternate between them (open→send frame→close, then open→read events→close) just like `load_extracted_images.rs` does, otherwise `IOHIDDevice … exclusive access` errors appear.
- Prefer driving hardware via the `fifine-daemon` socket service so every script/tool shares the same serialized HID access—emit newline-delimited JSON to `/tmp/fifine-d6.sock` instead of reimplementing the protocol per binary.
