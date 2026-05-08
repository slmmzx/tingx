# tingx (听写)

A Chinese language flashcard carousel application for language learners. Displays Chinese characters in tian-zi-ge (田字格) grids with pinyin annotations, with text-to-speech audio via the MiniMax API.

## Architecture

Monorepo with three Cargo workspace crates:

| Crate | Description |
|---|---|
| `tingx-backend` | Rust async HTTP server (Axum) - serves word lists, generates TTS audio |
| `tingx-fe` | WASM-based browser frontend (Leptos 0.7 CSR) - flashcard carousel UI |
| `share` | Shared types between frontend and backend |

## Features

- **Flashcard carousel** - Browse Chinese words with tian-zi-ge character grids and pinyin
- **Text-to-speech** - Automatic pronunciation audio via MiniMax API (Mandarin Chinese)
- **Auto-play mode** - Hands-free card rotation with configurable interval
- **Audio pre-fetching** - Proactive TTS loading for smooth playback
- **Word list management** - Create and share custom word lists
- **OCR input** - Extract Chinese text from images using Tesseract.js (in-browser)
- **Theme toggle** - Light/dark mode support
- **Pinyin generation** - Automatic pinyin with tone marks

## Tech Stack

| Layer | Technology |
|---|---|
| Backend | Rust, Axum 0.8, Tokio |
| Frontend | Rust, Leptos 0.7 (CSR), Trunk |
| Styling | Tailwind CSS 3.4 |
| TTS | MiniMax API |
| OCR | Tesseract.js (chi_sim+eng) |
| Storage | Flat files on disk |
| Auth | JWT (jsonwebtoken) |

## Getting Started

### Prerequisites

- Rust toolchain >= 1.85
- Node.js + npm (for Tailwind CSS)
- `trunk` CLI (`cargo install trunk`)
- A MiniMax API key

### Environment Variables

| Variable | Required | Description |
|---|---|---|
| `MINIMAX_KEY` | Yes | MiniMax TTS API key |
| `DATA_DIR` | Yes | Directory for storing word list files |
| `JWT_SECRET` | No | JWT secret (dev default only) |

### Run the Backend

```bash
export MINIMAX_KEY="your-key"
export DATA_DIR="./data"
cd tingx-backend
cargo run
# Listens on 0.0.0.0:9998
```

### Run the Frontend

**Terminal 1 - Tailwind CSS:**
```bash
cd tingx-fe
npm install
npm run tw
```

**Terminal 2 - Trunk dev server:**
```bash
cd tingx-fe
trunk serve
```

### Production Build

```bash
cd tingx-fe
npm run tw
trunk build
```

## API Routes

| Method | Route | Description |
|---|---|---|
| GET | `/api/tingx` | List all word lists |
| POST | `/api/tingx` | Create a new word list |
| GET | `/api/words?id={id}` | Get word list by ID |
| GET | `/api/gen-tts?text={text}` | Generate TTS audio |

## Frontend Routes

| Route | Description |
|---|---|
| `/tingx?id={id}` | Flashcard carousel view |
| `/create-tingx` | Create word lists (with OCR support) |

## License

MIT
