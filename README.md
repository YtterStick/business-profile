# Our Software Studio — Business Portfolio (Rust + Axum)

A product-led B2B software engineering portfolio showcasing two live production systems:

- **Tactiq** — Unified multi-tenant CRM, Finance & Billing, and Project Delivery OS ([Live App](https://tactiq-web.onrender.com/) · [Public Docs](https://tactiq-web.onrender.com/docs))
- **Evalo** — White-label classroom assessment SaaS with `<2s` OMR scanning and proctored online exam lobbies ([Live Platform](https://evalo-ph.pages.dev/platform) · [Interactive Demo](https://evalo-ph.pages.dev/platform#demo))

## Architecture

- Native **Rust + Axum 0.8** server-side rendered (SSR) web application with zero C/OpenSSL build dependencies.
- Embedded static assets (`static/styles.css`, `static/app.js`) compiled directly into the binary.
- All studio copy, product case studies, interactive preview tabs, and links live in [`src/portfolio.rs`](src/portfolio.rs) for single-file updates.
- Supports both live server mode and static HTML/CSS/JS export (`--export <dir>`).

## Commands

Run the local server (defaults to `http://127.0.0.1:3000`):

```powershell
cargo run
```

Run tests:

```powershell
cargo test
```

Build a release binary:

```powershell
cargo build --release
```

Export static files to `dist/` (optional static hosting):

```powershell
cargo run -- --export dist
```

## Routes

| Route | Purpose |
| --- | --- |
| `/` | Portfolio home with live production index, interactive product previews, capability proof, and engagement model |
| `/work/tactiq` | Full technical case study for Tactiq |
| `/work/evalo` | Full technical case study for Evalo |
| `/api/portfolio` | JSON representation of the portfolio dossier |
| `/health` | Health check JSON endpoint |

## Environment Variables

- `PORT` — TCP port (default `3000`)
- `HOST` — Bind address (default `127.0.0.1`, or `0.0.0.0` when `PORT` is set)
