# Carbon (weft app)

Browser UI prototype: browser, Initial setup, Carbon Config, Carbon Bonds, Search engines.
All content is sample data.

    weftc build      # frontend/ -> src/   (src/ is generated: never edit it)
    cargo run        # open the window

Where to edit (every file has a header comment explaining itself):

- `frontend/index.rs`        all logic and data. Start at its header and section map.
- `frontend/index.html`      the shell; picks which views show (v_top/v_left/v_main/v_right in index.rs).
- `frontend/views/*.html`    one file per screen (browser, setup, bonds, search, config-top/left/right).
- `frontend/style.css`       all styling, in numbered sections, themed by CSS variables.
- `frontend/components/`     the two icon components.

Backups of earlier states: `~/.local/share/weft-backups/20261206-154420/`.
