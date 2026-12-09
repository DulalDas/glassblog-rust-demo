# GlassDeck demo (Rust + WebAssembly)
Swipeable frosted-glass card deck for a Bangla tech blog. Demo concept, sample posts.

What is Rust
- `wasm/`: card physics compiled to WebAssembly (plain C-ABI): swipe spring, inertia, rubber-band at the ends, depth sorting, tilt spring, moving-light spring, and every card's 3D matrix. Build: `cargo build --release --target wasm32-unknown-unknown`.
- `server/`: Axum + Tokio server that serves the site and `/api/posts`, `/api/stack`. It is not running on GitHub Pages (static host); `docs/data/*.json` are its saved output.

What is not Rust
- JavaScript: reads touch/gyro input, forwards numbers to the WASM, writes its output into CSS.
- HTML/CSS: glass look and layout; the browser renders the 3D transforms.
