# WASM Canvas Portfolio

High-performance portfolio application built in **Rust** compiled to **WebAssembly**, rendering directly to an HTML5 2D Canvas context. It aggregates and displays projects and stats from both GitHub (`danielpos178`) and Codeberg (`danielpos178`).

---

## Architecture Overview

```
                          ┌───────────────────────────┐
                          │   GitHub & Codeberg APIs  │
                          └─────────────┬─────────────┘
                                        │
                                        ▼ (Build Time Script)
┌──────────────────────────────────────────────────────────────────────────────┐
│                            static/data.json                                  │
└──────────────────────────────────────┬───────────────────────────────────────┘
                                       │
                                       ▼ (Client-Side WASM Engine)
┌──────────────────────────────────────────────────────────────────────────────┐
│                               Rust WASM Engine                               │
│  ┌──────────────────┐    ┌────────────────────┐    ┌─────────────────────┐   │
│  │ Data & Cache     │    │  Layout Engine     │    │ Interactive Input   │   │
│  │ (localStorage)   ├─►  │  (Multi-Column)    ├─►  │ (Hover / Hit-Test)  │   │
│  └──────────────────┘    └────────────────────┘    └─────────────────────┘   │
│                                      │                                       │
│                                      ▼                                       │
│                         Canvas 2D Render Loop (60 FPS)                        │
│                   - Synthwave CRT Scanline Background Overlay                │
│                   - Dynamic Responsive Multi-Column Grid Cards               │
│                   - Interactive Pointer Glow & Navigation Click              │
└──────────────────────────────────────────────────────────────────────────────┘
```

- **Render Engine (`src/renderer/`):** Custom 2D Canvas rendering routines with frustum culling, HiDPI screen scaling (`devicePixelRatio`), CRT scanlines, and animated particle grid.
- **Web Audio API Engine (`src/renderer/audio.rs`):** Zero-dependency procedural Web Audio synthesis in Rust. Generates retro chiptune sound effects for card hovers, clicks, modal transitions, and ambient pentatonic synthwave arpeggios. Toggle mute anytime via top nav or hotkey `M`.
- **Tech Skill Matrix Visualizer (`src/renderer/skills.rs`):** Canvas proficiency visualizer featuring animated level progress bars, category groupings (Systems, WASM, Tooling), matching project count indicators, and interactive skill card selection that highlights matching repositories in real-time. Press `S` to cycle skills.
- **Interactive Pixel Workstation & Linux CLI Shell (`src/engine/terminal.rs`, `src/renderer/terminal_cli.rs`):** Clicking the pixel workstation computer monitor in the hero section opens a full interactive pop-up terminal shell (`daniel@portfolio:~$`). Supports Unix commands (`help`, `ls`, `cat`, `whoami`, `neofetch`, `skills`, `theme`, `matrix`, `clear`, `date`, `echo`, `ping`, `sudo`, `history`, `exit`), command history (`Up`/`Down`), tab completion, and chiptune sound feedback.
- **Multi-Theme Color Preset Switcher (`src/renderer/palette.rs`, `src/renderer/theme_selector.rs`):** Hand-curated, human-designed color presets (**Synthwave Sunset**, **Tokyo Night Neon**, **Dracula Cyber Dusk**, **Amber CRT Terminal**, **Cyber Matrix Stream**). Accessible via top nav badge dropdown or hotkey `T`.
- **Layout System (`src/renderer/layout.rs`):** Computes responsive multi-column bounds for profile statistics, filter tabs, skill matrix cards, search bar, language pills, workstation monitor screen, theme badge, and project cards based on viewport size.
- **Input & Hit-Testing (`src/engine/input.rs`):** Tracks pointer coordinates, calculates bounding-box hit tests for hovered cards, skill cards, workstation monitor, theme selector, search focus, language tag selection, sort dropdown, keyboard shortcuts (`/` for search, `S` for skill filter cycle, `T` for theme cycle, `M` for audio mute, `Esc` for modal/unfocus), and routes clicks to project URLs.
- **Data & Caching (`src/data/`):** Dual-tier data system. Loads client-side `localStorage` cache (1-hour TTL) or fetches static snapshot `./static/data.json`.

---

## Development & Build Instructions

### Prerequisites
- [Rust Toolchain](https://rustup.rs/) (`wasm32-unknown-unknown` target)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/)
- Python 3.x

### 1. Data Aggregation
To fetch and generate the latest `static/data.json` snapshot:
```bash
python3 scripts/fetch_data.py
```

### 2. Build WebAssembly Artifacts
Compile the Rust code into WebAssembly:
```bash
wasm-pack build --target web --release
```

### 3. Run Locally
Serve the directory with any static HTTP server:
```bash
python3 -m http.server 8000
```
Open `http://localhost:8000` in your browser.

---

## Keyboard Shortcuts

| Key | Action |
| --- | --- |
| `/` | Focus real-time Canvas project search bar |
| `S` / `s` | Cycle core skill matrix filters / clear skill filter |
| `T` / `t` | Cycle visual color theme presets (Synthwave, Tokyo Night, Dracula, Amber CRT, Matrix) |
| `M` / `m` | Mute / Unmute synthwave Web Audio synthesizer |
| `Esc` | Unfocus search bar / Close interactive README terminal modal |

---

## Technical Specifications & Features

- **Performance:** Render loop is optimized for zero heap allocations per frame tick.
- **Skill Matrix Visualizer:** Real-time tech skill proficiency meters and cross-component project grid highlighting.
- **Live Search & Sorting:** Real-time search query evaluation and multi-criteria sorting (Stars, Updated, Name, Forks) on Canvas.
- **Web Audio API:** Real-time waveform sound synthesis (`OscillatorNode`, `GainNode`) without heavy sample assets.
- **Offline / Rate-Limit Resilience:** Static JSON snapshot pre-bundled during build time ensures the portfolio works even under strict API rate limits.
- **Responsive Design:** Supports multi-column desktop grids, tablet layouts, and single-column mobile viewports.
- **Platform Badges:** Distinguishes between GitHub (`GH`) and Codeberg (`CB`) repositories with dedicated color palettes.

---

## License

MIT License.
