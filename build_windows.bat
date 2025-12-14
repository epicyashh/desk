@echo off
echo Building Windows Agent...
cd windows-agent
cargo build --release
if %errorlevel% neq 0 exit /b %errorlevel%
echo Build Complete!
echo Run: cargo run --release
cd ..
