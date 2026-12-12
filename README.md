# SILICON 01: FIRST LIGHT

<p align="center">
    <img src="./assets/first-light.gif" width="560">
</p>

A looping, trailer-style short rendered entirely on the CPU by [cpu_rasteriser](https://github.com/costott/cpu_rasteriser) and its engine. A chip powers on tile by tile, as the renderer's threads bin the screen; the Utah teapot assembles itself from triangles streaming out of the die; a warping, ray-marched mandelbulb hologram rises over it; then the chip erupts into a grid of the renderer's primitives and a montage of 56 worlds, cutting faster and faster until worlds blur into a white-out, before the screen shuts down tile by tile. It is the first of the `silicon` showcase series, which will grow as the engine does.

It uses SIMD shaders throughout, shadow maps, HDR bloom, ray marching, screen-space stylisation, and captions set from a signed-distance-field font (Inter Display).

## Running

```bash
cargo run --release
```

The first release build takes several minutes. Builds use `target-cpu=native` (`.cargo/config.toml`), so a binary is only guaranteed to run on the machine that built it.

Space pauses the director and lets you orbit the camera (arrow keys or WASD), Left and Right skip between acts, and Escape quits. Flags, after `--`:

- `--window <width>x<height>` sets the window's size (default 1280x720).
- `--scale <factor>` renders the scene at that fraction of the window's resolution (default 0.6, for smooth playback). Above 1 supersamples.
- `--from <seconds>` starts at that time.
- `--record <dir> [--fps <n>] [--to <seconds>]` renders every frame at a fixed time step to numbered PNGs, for encoding as a GIF or video, then exits. Frames are saved at the window's size. Frame time doesn't matter, so `--scale 2` gives the best quality.
- `--shots <dir> --at <t1,t2,…>` saves stills at the listed times, then exits.
- `--theme <name>` shows only that world whenever the montage is on screen.
- `--no-captions` leaves out every caption.
- `--soundtrack <file.wav> [--from <seconds>] [--to <seconds>]` renders the soundtrack to a WAV file without opening a window, then exits.

## Sound

The film has an original score and sound effects, mixed in Rust from instrument recordings and synthesis, and timed by the code that times the picture, so retiming the film retimes its sound. 

## Rendering a video

`media.sh` records the whole loop as a video with its soundtrack (`./media.sh video <out.mp4> [fps] [size]`, 1080p60 by default) or the silent, caption-free GIF above (`./media.sh gif <out.gif> [fps] [width]`) at full quality, supersampling every frame at twice the output resolution, and encodes it with ffmpeg, which must be on `PATH`. `./media.sh audio <video.mp4> <out.mp4>` renders the soundtrack afresh onto an existing video of the whole loop without recording it again. Run it from the repository root.

