# The site of Deep Truco

The page at [deeptruco.leonardopizzoquero.dev](https://deeptruco.leonardopizzoquero.dev). The engine is the Rust library of this
repository, compiled to WebAssembly, in a worker. The cards are dealt and played on the computer of the visitor.

```console
npm ci
npm run wasm        # compiles ./wasm into src/wasm; needs Rust
npm run strategy    # downloads the first round of every score into public/first (73 MB)
npm run dev
```

Each hand loads one file of the first round, 56 KB on average. When that round ends, the worker solves the other two.

Cloudflare builds and publishes the page on each push to `main`, with `npm run wasm && npm run strategy && npm run build` in this
folder. The visits are counted with Google Analytics, on that address only.
