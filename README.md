# Miterline Systems — Business Portfolio (Rust + Axum + Cloudflare Pages)

Custom software studio portfolio for **Miterline Systems** showcasing two live production systems:

- **Tactiq** — Unified multi-tenant CRM, Finance & Billing, and Project Delivery OS ([Live App](https://tactiq-web.onrender.com/) · [Public Docs](https://tactiq-web.onrender.com/docs))
- **CampusBento** — White-label classroom assessment SaaS with `<2s` OMR scanning and proctored online exam lobbies ([Live Platform](https://campus-bento.pages.dev/platform) · [Interactive Demo](https://campus-bento.pages.dev/platform#demo))

## Architecture

- Native **Rust + Axum 0.8** SSR server & static site exporter (`--export dist`).
- Embedded static assets (`static/styles.css`, `static/app.js`) compiled directly into the binary.
- All studio copy, product case studies, interactive previews, and links live in [`src/portfolio.rs`](src/portfolio.rs).
- **Cloudflare Pages Deployment (Zero Render Needed):** The `cf-pages` branch hosts the static export (`dist/`) plus [`cf-functions/api/inquiries.js`](cf-functions/api/inquiries.js) (copied to `/functions/api/inquiries.js`) for instant, zero-cold-start `POST /api/inquiries` email forwarding at the edge.

## Commands

Run the local server (defaults to `http://127.0.0.1:3000`):

```powershell
cargo run
```

Run tests:

```powershell
cargo test
```

Build release binary & export static site:

```powershell
cargo build --release
.\target\release\business-profile.exe --export dist
```

## Routes

| Route | Purpose |
| --- | --- |
| `/` | Portfolio home with live production index, interactive product previews, capability proof, and 4 engagement tracks |
| `/work/tactiq` | Full technical case study for Tactiq |
| `/work/campusbento` | Full technical case study for CampusBento (`/work/evalo` redirects here) |
| `/api/portfolio` | JSON representation of the portfolio dossier |
| `/api/inquiries` | Contact drawer `POST` endpoint (Axum locally, Cloudflare Pages Function in production) |
| `/health` | Health check JSON endpoint |

## Environment Variables (Email Forwarding)

Set these in Cloudflare Pages → **Settings → Environment variables** (or locally) to forward form inquiries into one inbox:

- `INQUIRY_TO_EMAIL` — Destination inbox (default `inquiries@miterlinesystems.com`)
- `INQUIRY_FROM_EMAIL` — Sender identity (default `Miterline Systems <inquiries@miterlinesystems.com>`)
- `RESEND_API_KEY` — Enables forwarding via Resend (`https://api.resend.com/emails`)
- `POSTMARK_SERVER_TOKEN` — Alternative forwarding via Postmark (`https://api.postmarkapp.com/email`)
