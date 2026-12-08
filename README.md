# GlassBlog demo (Rust + WebAssembly)
Concept homepage for a Bangla tech blog. Demo content, sample posts.

What is Rust:
- `wasm/` : 3D scene core compiled to WebAssembly (mesh generation of a torus knot and spheres, spring physics, model-matrix math). No wasm-bindgen, plain C-ABI exports. Build: `cargo build --release --target wasm32-unknown-unknown`.
- `server/src/main.rs` : Axum + Tokio server that serves the site and the JSON APIs (`/api/posts`, `/api/stack`). Not running on GitHub Pages (static host); `static/data/*.json` are its saved output.

What is not Rust: WebGL draw calls and GLSL shaders (JavaScript), HTML/CSS.
