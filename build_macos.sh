#!/bin/bash
set -e

echo "Building Rust Core..."
cd core
cargo build --release
cd ..

echo "Copying Artifacts..."
# Ensure libs directory exists
mkdir -p macos-controller/libs
cp target/release/libcore.a macos-controller/libs/
cp core/include/core.h macos-controller/Sources/CoreBridge/include/

echo "Building Swift App..."
cd macos-controller
swift build

echo "Build Complete! Run: cd macos-controller && swift run"
