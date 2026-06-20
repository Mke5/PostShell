# ApiClient CLI

A terminal-based API testing tool, built with Rust and [Ratatui](https://ratatui.rs/).

## Features

- Send HTTP requests (GET, POST, PUT, PATCH, DELETE) from the terminal
- Organize requests into collections
- Set query parameters, headers, request body (JSON, Form Data, Raw)
- Authentication: API Key, Bearer Token, Basic Auth
- Pre-request scripting (`set_var NAME VALUE`, comments)
- Environment variables with `{{VAR_NAME}}` interpolation
- Response viewer with body, headers, and info tabs
- Request history
- Import/export collections as JSON
- Atomic file saves with automatic corruption recovery

## Installation

```bash
cargo install --path .
```

The binary is named `apiclient_cli`.

## Usage

```bash
apiclient_cli
```

Data is persistently stored at `~/.local/share/api_client/` (Linux).

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| **Global** | |
| `q` / `Ctrl+C` | Quit |
| `?` | Show/hide help |
| `Tab` | Switch panel |
| `Esc` | Go back / cancel |
| **Collections Panel** | |
| `↑` `↓` | Navigate |
| `←` `→` | Navigate collections |
| `Enter` | Open request |
| `c` | New collection |
| `r` | New request |
| `Del` | Delete selected |
| `D` | Delete collection |
| `i` | Import collection |
| `x` | Export collection |
| **Request Editor** | |
| `Enter` / `F5` | Send request |
| `u` | Edit URL |
| `m` | Cycle method forward |
| `M` | Cycle method backward |
| `s` | Save request |
| `Tab` | Next tab (Params/Headers/Body/Auth/Script) |
| `a` | Add param/header row |
| `d` | Delete selected row |
| `Space` | Toggle enabled |
| `t` | Cycle body type |
| `T` | Cycle auth type |
| `1` / `2` | Edit auth fields |
| `n` | Rename request |
| **Response Panel** | |
| `↑` `↓` | Scroll |
| `Tab` | Next response tab |
| **History Panel** | |
| `↑` `↓` | Navigate |
| `Enter` | Load request |
| `x` | Clear history |
| **Environments Panel** | |
| `↑` `↓` | Navigate |
| `Enter` | Activate environment |
| `n` / `N` | New environment |
| `a` / `A` | Add variable |
| `d` / `Del` | Delete variable |
| `←` `→` | Navigate variables |

## License

MIT
