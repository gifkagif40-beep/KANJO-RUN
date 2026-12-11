# KANJO RUN — Honda Civic EK9 prototype

This branch is configured to load the actual Honda Civic EK9 model converted from the Assetto Corsa KN5 archive supplied in this chat. The player car is no longer a procedural box-shaped stand-in.

## Required model

The game loads `assets/honda-civic-ek9.glb#Scene0`. Add the supplied `honda-civic-ek9.glb` file to that exact path. The Windows build workflow is triggered when this asset is pushed to `main`.

## Controls

- W / Up: accelerate
- S / Down: reverse / brake
- A / Left: steer left
- D / Right: steer right

The camera smoothly follows behind the car and keeps its aim on the vehicle body.

## Windows build

After the GLB is present in `assets/`, the GitHub Actions workflow builds the release executable and packages it together with the model as `KANJO-RUN-Honda-Windows.zip`. You can also launch the workflow manually from the Actions tab.

## Prototype status

This is a playable technical prototype, not a finished commercial game. The road remains a procedural touge test course, and the controller is basic keyboard driving rather than a full tire/suspension simulation. The static GLB conversion does not include the Assetto Corsa KS steering/gear animations.

## Asset rights

Please confirm the original mod author's license before redistributing the model publicly or using it in a commercial release.
