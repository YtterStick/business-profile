use crate::portfolio::StudioProfile;
use crate::views::html::escape;

pub fn render_page(
    studio: &StudioProfile,
    title: &str,
    description: &str,
    active_nav: &str,
    body_html: &str,
) -> String {
    let home_class = if active_nav == "home" { " is-active" } else { "" };
    let api_base = std::env::var("API_BASE_URL").unwrap_or_default();
    let api_base = api_base.trim().trim_end_matches('/');

    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{title}</title>
  <meta name="description" content="{description}">
  <meta name="api-base" content="{api_base}">
  <meta name="theme-color" content="#0B1B34">
  <link rel="icon" type="image/svg+xml" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none'%3E%3Crect width='24' height='24' rx='4' fill='%230B1B34'/%3E%3Crect x='5' y='6' width='5' height='12' fill='%23FFFFFF'/%3E%3Crect x='12' y='6' width='7' height='5' fill='%231D4ED8'/%3E%3Crect x='12' y='13' width='7' height='5' fill='%23FFFFFF' opacity='0.45'/%3E%3C/svg%3E">
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400;500&family=IBM+Plex+Sans:wght@400;500;600&family=Manrope:wght@500;600;700;800&display=swap" rel="stylesheet">
  <script>
    (function () {{
      try {{
        var saved = localStorage.getItem('studio-theme');
        if (saved === 'dark' || saved === 'light') {{
          document.documentElement.setAttribute('data-theme', saved);
        }} else {{
          document.documentElement.setAttribute('data-theme', 'light');
        }}
        if (!window.matchMedia || !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {{
          document.documentElement.classList.add('js-motion');
        }}
      }} catch (e) {{
        document.documentElement.setAttribute('data-theme', 'light');
      }}
    }})();
  </script>
  <link rel="stylesheet" href="/assets/styles.css">
</head>
<body>
  <a class="skip-link" href="#main">Skip to content</a>

  <header class="site-header">
    <div class="container header-inner">
      <a class="brand{home_class}" href="/" aria-label="{studio_name} — Home">
        <svg class="brand-mark" width="26" height="26" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <rect width="24" height="24" rx="4" fill="var(--navy)"/>
          <rect x="5" y="6" width="5" height="12" fill="#FFFFFF"/>
          <rect x="12" y="6" width="7" height="5" fill="#3B82F6"/>
          <rect x="12" y="13" width="7" height="5" fill="#FFFFFF" opacity="0.45"/>
        </svg>
        <span class="brand-name">{studio_name}</span>
      </a>

      <nav class="site-nav" id="primary-nav" aria-label="Primary navigation">
        <a href="/#products">Work</a>
        <a href="/#capabilities">Capabilities</a>
        <a href="/#engagement">Approach</a>
        <button class="btn btn-cobalt nav-mobile-cta" type="button" data-open-drawer>Start a Conversation</button>
      </nav>

      <div class="header-actions">
        <button class="theme-toggle" type="button" data-theme-toggle aria-label="Toggle color theme">
          <svg class="icon-moon" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 12.79A9 9 0 1 1 11.21 3a7 7 0 0 0 9.79 9.79z"/>
          </svg>
          <svg class="icon-sun" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="4"/>
            <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41"/>
          </svg>
          <span class="theme-toggle-label" data-theme-label>Dark</span>
        </button>

        <button class="btn btn-cobalt header-cta" type="button" data-open-drawer>Start a Conversation</button>

        <button class="nav-toggle" type="button" data-nav-toggle aria-controls="primary-nav" aria-expanded="false" aria-label="Toggle menu">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
            <path d="M4 7h16M4 12h16M4 17h16"/>
          </svg>
        </button>
      </div>
    </div>
    <div class="scroll-progress" aria-hidden="true"><span data-scroll-progress></span></div>
  </header>

  <main id="main">
{body_html}
  </main>

  <footer class="site-footer">
    <div class="container footer-grid">
      <div class="footer-brand-col">
        <div class="footer-brand">
          <svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <rect width="24" height="24" rx="4" fill="var(--navy)"/>
            <rect x="5" y="6" width="5" height="12" fill="#FFFFFF"/>
            <rect x="12" y="6" width="7" height="5" fill="#3B82F6"/>
            <rect x="12" y="13" width="7" height="5" fill="#FFFFFF" opacity="0.45"/>
          </svg>
          <span>{studio_name}</span>
        </div>
        <p class="footer-copy">{footer_note}</p>
      </div>

      <div class="footer-col">
        <p class="footer-heading">Portfolio</p>
        <ul>
          <li><a href="/#products">Work</a></li>
          <li><a href="/work/tactiq">Tactiq — Business OS</a></li>
          <li><a href="/work/campusbento">CampusBento — Assessment SaaS</a></li>
          <li><a href="/#capabilities">Capabilities</a></li>
          <li><a href="/#engagement">Approach</a></li>
        </ul>
      </div>

      <div class="footer-col">
        <p class="footer-heading">Live Deployments</p>
        <ul>
          <li><a href="https://tactiq-web.onrender.com/" target="_blank" rel="noopener noreferrer">Tactiq Live App <span aria-hidden="true">↗</span></a></li>
          <li><a href="https://tactiq-web.onrender.com/docs" target="_blank" rel="noopener noreferrer">Tactiq Public Docs <span aria-hidden="true">↗</span></a></li>
          <li><a href="https://campus-bento.pages.dev/platform" target="_blank" rel="noopener noreferrer">CampusBento Live Platform <span aria-hidden="true">↗</span></a></li>
          <li><a href="https://campus-bento.pages.dev/platform#demo" target="_blank" rel="noopener noreferrer">CampusBento Interactive Demo <span aria-hidden="true">↗</span></a></li>
        </ul>
      </div>
    </div>
    <div class="container footer-bottom">
      <span class="mono">© 2026 {studio_name_upper}</span>
      <span class="mono footer-meta-verify">0 CONSOLE ERRORS · RUST · AXUM · SSR · <a class="footer-meta-link" href="/api/portfolio">/API/PORTFOLIO <span aria-hidden="true">↗</span></a></span>
    </div>
  </footer>

  <div class="drawer-overlay" id="contact-drawer" role="dialog" aria-modal="true" aria-labelledby="drawer-title" aria-hidden="true" hidden>
    <div class="drawer-backdrop" data-close-drawer></div>
    <div class="drawer-panel" role="document">
      <div class="drawer-head">
        <div>
          <p class="eyebrow drawer-eyebrow">DIRECT INQUIRY</p>
          <h2 id="drawer-title">Start a Conversation</h2>
        </div>
        <button class="drawer-close" type="button" data-close-drawer aria-label="Close contact drawer">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true">
            <path d="M18 6L6 18M6 6l12 12"/>
          </svg>
        </button>
      </div>

      <div class="drawer-body">
        <div class="drawer-email-box">
          <div>
            <span class="mono drawer-email-lbl">DIRECT EMAIL</span>
            <span class="mono drawer-email-addr" data-email-value>{contact_email}</span>
          </div>
          <button class="btn btn-secondary btn-copy" type="button" data-copy-email="{contact_email}">Copy Email</button>
        </div>

        <form class="drawer-form" id="inquiry-form" novalidate>
          <fieldset class="drawer-fieldset">
            <legend class="mono drawer-field-lbl">ENGAGEMENT TRACK</legend>
            <div class="track-selector">
              <label class="track-option">
                <input type="radio" name="track" value="Custom Multi-Tenant SaaS" checked>
                <span class="track-option-box">
                  <span class="track-option-title">Custom Multi-Tenant SaaS</span>
                  <span class="track-option-sub">End-to-end platform architecture &amp; build</span>
                </span>
              </label>
              <label class="track-option">
                <input type="radio" name="track" value="Internal Operations & ERP">
                <span class="track-option-box">
                  <span class="track-option-title">Internal Operations &amp; ERP</span>
                  <span class="track-option-sub">Consolidate spreadsheets &amp; approvals</span>
                </span>
              </label>
              <label class="track-option">
                <input type="radio" name="track" value="White-Label Portal">
                <span class="track-option-box">
                  <span class="track-option-title">White-Label Portal</span>
                  <span class="track-option-sub">Branded multi-tenant partner or campus app</span>
                </span>
              </label>
              <label class="track-option">
                <input type="radio" name="track" value="Custom Software &amp; System Integration">
                <span class="track-option-box">
                  <span class="track-option-title">Custom Software &amp; System Integration</span>
                  <span class="track-option-sub">Bespoke web apps, feature additions, or existing systems</span>
                </span>
              </label>
            </div>
          </fieldset>

          <div class="drawer-field">
            <label class="mono drawer-field-lbl" for="inquiry-name">NAME</label>
            <input class="drawer-input" id="inquiry-name" name="name" type="text" autocomplete="name" placeholder="Your name or organization" required>
          </div>

          <div class="drawer-field">
            <label class="mono drawer-field-lbl" for="inquiry-email">WORK EMAIL</label>
            <input class="drawer-input" id="inquiry-email" name="email" type="email" autocomplete="email" placeholder="name@company.com" required>
          </div>

          <div class="drawer-field">
            <label class="mono drawer-field-lbl" for="inquiry-message">PROJECT BRIEF</label>
            <textarea class="drawer-input drawer-textarea" id="inquiry-message" name="message" rows="4" placeholder="Briefly describe the workflow, system, or timeline you are planning." required></textarea>
          </div>

          <div class="drawer-status" data-form-status role="status" aria-live="polite" hidden></div>

          <button class="btn btn-cobalt drawer-submit" type="submit" data-submit-btn>Send Project Brief</button>
        </form>

        <div class="drawer-confirmation" id="inquiry-confirmation" role="status" aria-live="polite" tabindex="-1" hidden>
          <div class="confirm-mark" aria-hidden="true">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
              <polyline points="20 6 9 17 4 12"/>
            </svg>
          </div>
          <p class="eyebrow confirm-eyebrow">INQUIRY RECEIVED</p>
          <h3 class="confirm-title">Project brief submitted.</h3>
          <p class="confirm-msg">Brief received — we’ll reply to <strong data-confirm-email></strong> within 24 hours.</p>
          <p class="confirm-meta mono">TRACK · <span data-confirm-track></span></p>
          <div class="confirm-actions">
            <button class="btn btn-secondary" type="button" data-reset-inquiry>Send Another Brief</button>
            <button class="btn btn-cobalt" type="button" data-close-drawer>Close</button>
          </div>
        </div>
      </div>
    </div>
  </div>

  <script src="/assets/app.js" defer></script>
</body>
</html>
"##,
        title = escape(title),
        description = escape(description),
        api_base = escape(api_base),
        studio_name = escape(studio.name),
        studio_name_upper = escape(&studio.name.to_uppercase()),
        contact_email = escape(studio.contact_email),
        footer_note = escape(studio.footer_note),
        home_class = home_class,
        body_html = body_html,
    )
}

pub fn render_not_found(studio: &StudioProfile) -> String {
    let body = r#"
    <section class="section">
      <div class="container not-found">
        <p class="eyebrow">HTTP 404</p>
        <h1>Page not found.</h1>
        <p class="lead">The route you requested does not exist in this portfolio. Inspect the live systems directly from the portfolio index.</p>
        <div class="btn-row">
          <a class="btn btn-primary" href="/">Return to Portfolio</a>
          <a class="btn btn-secondary" href="/work/tactiq">Tactiq Case Study</a>
          <a class="btn btn-secondary" href="/work/campusbento">CampusBento Case Study</a>
        </div>
      </div>
    </section>
"#;
    render_page(
        studio,
        &format!("Page Not Found — {}", studio.name),
        studio.description,
        "",
        body,
    )
}
