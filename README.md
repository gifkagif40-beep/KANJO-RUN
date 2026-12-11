# KANJO RUN — Honda Civic EK9 prototype

This private project uses the actual HSRC Honda Civic [EK9] Turbo model (1998) rather than a procedural car stand-in.

## Model handling

The Windows build workflow fetches the publicly listed HSRC version 1.04 archive, checks the ZIP, converts its unencrypted KN5 model to a self-contained GLB with the assetto-corsa-gltf converter, and packages that asset beside the executable. The repository itself remains private and does not commit the third-party model.

Source listing: https://stmods.org/assetto_corsa/mods/honda_civic_ek9_turbo_by_hsrc_for_assetto_corsa/

The game loads assets/honda-civic-ek9.glb through Bevy's glTF scene loader. The selected livery is Championship White.

## Controls

- W / Up: accelerate
- S / Down: reverse / brake
- A / Left: steer left
- D / Right: steer right

The camera follows behind the car and keeps its aim on the vehicle body.

## Windows build

GitHub Actions downloads and converts the model, builds the release executable, then packages both the executable and the GLB together as KANJO-RUN-Honda-Windows.zip. A push to the main project files starts the workflow; it can also be started manually from the Actions tab.

## Prototype status

This is a playable technical prototype, not a finished commercial game. The road is still a procedural touge test course, and vehicle control is a basic keyboard prototype rather than a complete tire/suspension simulation. Assetto Corsa KS steering and gear animations and the encrypted physics package are not imported.

## Asset rights

The model is credited to HSRC in the public listing. Keep this repository private and verify the original author's terms before public distribution or commercial use.
