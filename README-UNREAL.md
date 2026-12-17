# KANJO RUN — Unreal Engine migration

The Unreal project lives in `KANJORUN.uproject` and targets Unreal Engine **5.9**.

## Direction
- C++ gameplay foundation with Enhanced Input.
- Chaos Vehicles as the vehicle simulation foundation.
- Import the existing Honda Civic EK9 GLB and convert it to Unreal-ready meshes/materials.
- Build a real road collision surface that matches the visible road.
- Independent suspension tuning, tire forces, handbrake, weight transfer and drift handling.
- Chase / hood / cockpit / orbit camera modes.
- Car selection and an extensible vehicle data registry.
- Scalable rendering presets for lower-end PCs.

## Important
The old Bevy/Rust project is retained as a reference. It is not part of this Unreal build.

A successful source commit is not a tested game build. Packaging a Windows executable requires an Unreal Engine 5.9 installation and a Windows build environment with the required toolchain.
