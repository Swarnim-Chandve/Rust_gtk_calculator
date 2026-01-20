# GTK Playground — Simple Calculator

A small GTK4 calculator written in Rust. It demonstrates a minimal GUI using `gtk4` with basic arithmetic (+, -, *, /), decimal support, clear, and equals.

- UI and logic: [`crate::build_ui`](src/main.rs)  
- Entry point: [`crate::main`](src/main.rs)  
- Project manifest: [Cargo.toml](Cargo.toml)  
- Source: [src/main.rs](src/main.rs)

Requirements
- Rust toolchain (this project was built with a nightly toolchain)
- GTK 4 development libraries installed on your system
  - On Debian/Ubuntu: `sudo apt install libgtk-4-dev` (or your distro's equivalent)

Build and run
```sh
cargo run
```
- The calculator supports single binary operations like 12 + 34. Results replace the display and the next digit press clears the previous result.

- See implementation for details in crate::build_ui.
