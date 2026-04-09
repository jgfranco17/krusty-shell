# Project scripts & helpers

# Show available commands
_default:
    @just --list --unsorted

# Run the development application
run:
    @echo "Running the application in development mode..."
    @npm run tauri dev
