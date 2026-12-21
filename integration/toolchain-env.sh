# Source from repository root in the provided build workspace. Other machines use Rust 1.93.0 from rustup.
if [ -d "$PWD/../aero-toolchain/1.93.0/bin" ]; then export PATH="$PWD/../aero-toolchain/1.93.0/bin:$PATH"; export CARGO_HOME="$PWD/../aero-cargo"; fi
