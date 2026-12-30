#!/bin/bash
# Builds the Vulkan renderer: the Rust library and the game's shaders compiled to SPIR-V (vulkan/spirv).
# Needs Rust and LWJGL's shaderc jars; SHADERC_CP may name them (default: the Gradle cache). Run from anywhere in Git Bash.
set -e; cd "$(dirname "$0")/.."; JB="${JB:-$HOME/.gradle/jdks/eclipse_adoptium-25-amd64-windows.2/bin}"
if [ -z "$SHADERC_CP" ]; then G="$HOME/.gradle/caches/modules-2/files-2.1/org.lwjgl"; SHADERC_CP=$(ls "$G"/lwjgl/3.4.3/*/lwjgl-3.4.3{,-natives-windows}.jar "$G"/lwjgl-shaderc/3.4.3/*/lwjgl-shaderc-3.4.3{,-natives-windows}.jar | while read -r f; do cygpath -m "$f"; done | paste -sd';'); fi
(cd vulkan && cargo build --release --locked --offline)
mkdir -p vulkan/target/tool; "$JB/javac" -cp "$SHADERC_CP" -d vulkan/target/tool vulkan/shaders/SpirvBuild.java
"$JB/java" --enable-native-access=ALL-UNNAMED -cp "$SHADERC_CP;vulkan/target/tool" SpirvBuild res/shaders vulkan/spirv vulkan/shaders/programs.txt | grep -v '^ok'
cp vulkan/shaders/pipelines.txt vulkan/spirv/
echo "Start the game with: -Dengine.backend=vulkan -Dengine.vulkan=vulkan/target/release/hpvulkan.dll -Dengine.spirv=vulkan/spirv"
