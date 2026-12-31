#!/bin/bash
# Builds the Vulkan renderer: the Rust library and the game's shaders compiled to SPIR-V (vulkan/spirv).
# Needs Rust and Python. Run from anywhere in Git Bash.
set -e; cd "$(dirname "$0")/.."
(cd vulkan && cargo build --release --locked --offline)
python tools/shaders.py
echo "Start the game with: -Dengine.spirv=vulkan/spirv (the Java original also needs -Dengine.backend=vulkan -Dengine.vulkan=vulkan/target/release/hpvulkan.dll)"
