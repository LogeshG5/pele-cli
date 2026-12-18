# pele-cli

A fast, self-contained Rust CLI that renders Mermaid diagrams to SVG using [obsidianmd/pele](https://github.com/obsidianmd/pele), embedded via QuickJS (`rquickjs`).

No Node.js or headless browser required at runtime.

## Features

- **Zero runtime dependencies**: `pele.global.js` is embedded directly into the compiled binary.
- **Fast & synchronous**: Runs in-process using QuickJS without spinning up a browser.
- **Custom CSS theming**: Optionally inject a `<style>` block into the generated SVG to override `--pele-*` CSS variables.

## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (2021 edition or later).
- `patch` utility (required by `rquickjs-sys` during build).

Install `patch` on Ubuntu/Debian:

```bash
sudo apt-get install -y patch
```

## Setup & Build

1. Clone the repository.

2. Download `pele.global.js`:

   ```bash
   mkdir -p assets
   curl -sL "https://cdn.jsdelivr.net/npm/pele@1/dist/pele.global.js" -o assets/pele.global.js
   ```

3. Build the release binary:

   ```bash
   cargo build --release
   ```

   The compiled binary will be available at:

   ```text
   ./target/release/pele-cli
   ```

## Usage

```bash
pele-cli --input <INPUT_FILE> --output <OUTPUT_FILE> [--css <CSS_FILE>]
```

### Options

| Flag | Short | Description |
|---|---|---|
| `--input <FILE>` | `-i` | Path to the input Mermaid (`.mmd`) file |
| `--output <FILE>` | `-o` | Path to the output SVG (`.svg`) file |
| `--css <FILE>` | `-c` | Optional path to a custom CSS file to embed in the SVG |
| `--help` | `-h` | Print help information |
| `--version` | `-V` | Print version information |

## Examples

### Basic Rendering

```bash
./target/release/pele-cli -i diagram.mmd -o diagram.svg
```

### Rendering with Custom CSS

```bash
./target/release/pele-cli -i diagram.mmd -o diagram.svg -c style.css
```

## Custom CSS Styling

Pele outputs SVGs styled with `--pele-*` CSS custom properties.

You can override these properties by creating a `style.css` file and passing it through the `--css` option.

Example `style.css`:

```css
svg {
  --pele-bg: #1e1e2e;
  --pele-fg: #cdd6f4;
  --pele-muted: #6c7086;
  --pele-accent: #89b4fa;
  --pele-border: #45475a;
  --pele-font: "Inter", "Segoe UI", system-ui, sans-serif;

  background-color: var(--pele-bg);
}
```

## License

MIT
