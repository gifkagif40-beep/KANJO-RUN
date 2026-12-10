# KANJO RUN

A Japanese touge driving game prototype built with Rust and Bevy.

## Current prototype

- Bevy 0.20 application scaffold
- Temporary 3D greybox road and test car
- Keyboard controls: W/S or Up/Down to drive, A/D or Left/Right to steer
- Automated Windows release build via GitHub Actions

## Build locally

```powershell
cargo build --release
```

The Windows executable is written to `target/release/kanjo-run.exe`.

## Important status

This is an early technical greybox, not the finished game. The Honda Civic EK9 Assetto Corsa model, real Irohazaka track, vehicle tire physics, wheel/gamepad input, audio, and multiplayer are not integrated yet. The Assetto Corsa model must be converted and used in accordance with its author's license.

## Get the Windows build

Open the repository's **Actions** tab, select the latest successful **Build Windows EXE** run, and download the `KANJO-RUN-Windows` artifact.
