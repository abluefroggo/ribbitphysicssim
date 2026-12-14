Physics sim meow :3
# Ribbit Physics

A lightweight 2D physics sim written in Rust

Ribbit physics is an experimental physics sandbox built from scratch with minimal dependencies, custom vector mathematics (ouch painful to implement), fixed timestep simulation, and fast ish rendering with 'wgpu' (even more painful to implement).

I did this as a project to explore wgpu, more of rust, and because i <3 Physics

In VERY early development
ദ്ദി(˵ •̀ ᴗ - ˵ ) ✧  

## right now it (idk english doesnt make sense my brain is fried rn):
- fixed timestep physics, simulates a particle using position, velocity, acceleraiton
- custom 2d vector implementation
- interactive controls, pause/resume -> space, r -> reset, w -> vy++, s -> vx++
- rendering by wgpu, window and event management by winit, glyphon on screen text rendering, etc
- on screen particle position, velocity, accleration, key tutorial thing with glyphon
## Controls
i guess i covered this earlier, i am a sucker for a good table tho
| key | action |
| :--- | :--- |
| `Space` | Pause/Resume simulation |
| `R` | reset simulation |
| `W` | increase vy (short for vertical velocity) |
| `S` | decrease vy (short for vertical velocity) |
| `Esc` | exit |
| `Close button` | what do you think XP |
## Screenshots
<img src="demo.png" width="400"/>
    
## installation
you can download or build from source
- download is at [./dist](./dist) only macos rn tho. you download it and run the executable. there might be warnings about it being a virus. it is not a virus.
- build from source

ok so to build from source
u need [Rust](https://www.rust-ang.org/tools/install), cargo, a gpu and graphics drivers compatible with wgpu

ok so u
1. clone the repository:
```bash
git clone https://github.com/abluefroggo/ribbitphysicssim
cd ribbitphysicssim/ribbitphysics
```
2. build optimized release:
```bash
cargo build --release
```
3. run:
```bash
cargo run --release
```
you get a compiled executable in target/release i think
( ˶ˆᗜˆ˵ )

## what's next?
Check out [TODO.md](./TODO.md) if you want to see what's planned!. :D
