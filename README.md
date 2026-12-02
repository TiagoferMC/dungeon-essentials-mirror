# Dungeon Essentials

Roguelike developed by Tiagofer and Viki Vice in Rust using Raylib.

## Build Instructions

The game uses a hot-reloading dynamic library for easy development, and as such building isnn't as straight-forward.
First, build the main binary:
```
cargo build -p app
```
Then, build the library, as it needs a stub game binary so linking can work properly (blame raylib):
```
cargo build -p lib
```
Finally, you can run the game:
```
cargo run -p app

```
This allows for editing of any code in `./lib` while the game is open, recompile just the library with the same `cargo build -p lib` as above, and then press `F5` with the game window focused, and it'll reload in-place.

If compiling a release build, the library is statically linked. Be sure to use `--no-default-features` to ennsure the hot-reloading logic doesn't travel with it.
```
cargo build --release --no-default-features -p app
```

There is a `.cargo/config.toml` file which contains a few easy-to-use aliases:

`cargo build-app` for `cargo build -p app`
`cargo build-lib` for `cargo buid -p lib`
`cargo run-app` for `cargo run -p app`
`cargo build-rel` for `cargo build --release --no-default-features -p app`
`cargo run-rel` for `cargo run --release --no-default-features -p app`
`cargo build-win-rel` for `cargo build --release --no-default-features --target x86_64-pc-windows-gnu -p app`

