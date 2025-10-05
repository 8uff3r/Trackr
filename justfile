[parallel]
main: ui api
# Run ui
ui:
    unbuffer cargo tauri dev | while read line; do echo "[UI] $line"; done

# Run migrations
migrations:
    unbuffer cargo run --package api --bin migrate | while read line; do echo "[API] $line"; done
# Run api
api:
    unbuffer cargo run --package api --bin api | while read line; do echo "[API] $line"; done


