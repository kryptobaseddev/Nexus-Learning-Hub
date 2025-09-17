#!/bin/bash

echo "🚀 Perfect Rust App Launcher for Fedora"
echo "======================================="

cd /mnt/projects/RUST/Learning/03-perfect-rust-app

# Fix for Fedora Wayland/GBM issues
export WEBKIT_DISABLE_COMPOSITING_MODE=1

# Alternative: Use X11 backend if needed
# export GDK_BACKEND=x11

echo "✨ Starting the app..."

# Keep the app running
while true; do
    ./target/debug/perfect-rust-app
    
    if [ $? -ne 0 ]; then
        echo "⚠️  App closed. Press Ctrl+C to exit or wait 3 seconds to restart..."
        sleep 3
    else
        break
    fi
done