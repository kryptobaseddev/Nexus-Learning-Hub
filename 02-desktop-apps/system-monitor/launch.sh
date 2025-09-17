#!/bin/bash

# Perfect Rust App Launcher Script
# This script launches the Tauri desktop application on Fedora

echo "🚀 Launching Perfect Rust App..."
echo "================================"

# Set the working directory
cd /mnt/projects/RUST/Learning/03-perfect-rust-app

# Fix for Fedora GBM buffer issues
export WEBKIT_DISABLE_COMPOSITING_MODE=1

# Alternative environment variables if needed
# export GDK_BACKEND=x11
# export DISPLAY=:0

# Check if the app is already built
if [ ! -f "target/debug/perfect-rust-app" ]; then
    echo "⏳ Building the app (first time may take a while)..."
    cargo build
fi

# Launch the app
echo "✨ Starting the Tauri app..."
cargo run

# If the above fails, try running the binary directly
if [ $? -ne 0 ]; then
    echo "🔄 Trying direct binary execution..."
    ./target/debug/perfect-rust-app
fi