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

## Split Deployment (Cloudflare Pages + Render)

- **Backend (Render):** Deploy this repository via [`render.yaml`](render.yaml) and [`Dockerfile`](Dockerfile). The service exposes `/health`, `/api/portfolio`, and `POST /api/inquiries` with CORS configured via `ALLOWED_ORIGINS`.
- **Frontend (Cloudflare Pages):** Export `dist/` with `API_BASE_URL` pointing to your Render backend URL so the contact drawer submits directly to Render:

```powershell
$env:API_BASE_URL = "https://business-profile-api.onrender.com"
.\target\release\business-profile.exe --export dist
Remove-Item Env:API_BASE_URL
```

The export includes `404.html`, `favicon.ico`, `_redirects` (`/api/portfolio` → `/api/portfolio.json`), and `_headers`.

## Routes

| Route | Purpose |
| --- | --- |
| `/` | Portfolio home with live production index, interactive product previews, capability proof, and engagement model |
| `/work/tactiq` | Full technical case study for Tactiq |
| `/work/evalo` | Full technical case study for Evalo |
| `/api/portfolio` | JSON representation of the portfolio dossier |
| `/api/inquiries` | Contact drawer `POST` endpoint with CORS and field validation |
| `/health` | Health check JSON endpoint |

## Environment Variables

- `PORT` — TCP port (default `3000`)
- `HOST` — Bind address (default `127.0.0.1`, or `0.0.0.0` when `PORT` is set)
- `API_BASE_URL` — Optional backend origin injected into `<meta name="api-base">` during static export
- `ALLOWED_ORIGINS` — Comma-separated CORS allowlist (default `*`)
- `INQUIRY_TO_EMAIL` — Destination inbox for forwarded project briefs (default `inquiries@oursoftwarestudio.dev`)
- `INQUIRY_FROM_EMAIL` — Sender identity for forwarded emails (default `Our Software Studio <inquiries@oursoftwarestudio.dev>`)
- `RESEND_API_KEY` — Enables single-inbox email forwarding via Resend (`https://api.resend.com/emails`)
- `POSTMARK_SERVER_TOKEN` — Alternative email forwarding via Postmark (`https://api.postmarkapp.com/email`) when `RESEND_API_KEY` is unset
