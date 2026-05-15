# Moon Phase Simulator

A small 3D Bevy simulation that shows:

- the Moon's visible phase as seen from Earth
- the Moon orbiting Earth
- Earth orbiting the Sun
- a toggleable orbital overview for the whole system

## Preview

### Earth View

![Earth view preview](assets/screenshots/real-earth-view.png)

### Orbit Overview

![Orbit overview preview](assets/screenshots/real-orbit-view.png)

## Features

- 3D Sun, Earth, and Moon scene
- Earth-based moon phase camera
- Orbit overview camera
- Procedural textures for the Sun, Earth, clouds, and Moon
- Starfield background and solar glow
- Orbit guides for Earth and Moon

## Controls

- `V`: toggle camera view
- `Space`: pause / resume
- `Up`: increase simulation speed
- `Down`: decrease simulation speed
- `R`: reset time

## Run

```bash
cargo run
```

## Built With

- [Rust](https://www.rust-lang.org/)
- [Bevy](https://bevyengine.org/)
