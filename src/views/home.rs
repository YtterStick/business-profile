use crate::portfolio::{ProductCaseStudy, StudioProfile};
use crate::views::html::escape;
use crate::views::layout::render_page;

pub fn render_home(studio: &StudioProfile) -> String {
    let mut hero_systems = String::new();
    for product in &studio.products {
        hero_systems.push_str(&format!(
            r#"
          <a class="hero-system-item" href="/work/{slug}">
            <div class="hs-top">
              <span class="mono hs-idx">{index}</span>
              <span class="hs-live"><span class="hs-dot" aria-hidden="true"></span>LIVE</span>
            </div>
            <div class="hs-name">{name}</div>
            <div class="hs-meta">{category}</div>
            <div class="hs-host mono">{host} <span class="hs-arrow" aria-hidden="true">→</span></div>
          </a>"#,
            slug = escape(product.slug),
            index = escape(product.index),
            name = escape(product.name),
            category = escape(product.category),
            host = escape(product.primary_link.note),
        ));
    }

    let mut plates_html = String::new();
    for (idx, product) in studio.products.iter().enumerate() {
        let reverse_cls = if idx % 2 == 1 {
            " showcase-plate--reverse"
        } else {
            ""
        };
        let visual_html = if product.slug == "tactiq" {
            render_tactiq_visual(product)
        } else {
            render_evalo_visual(product)
        };
        plates_html.push_str(&render_showcase_plate(product, &visual_html, reverse_cls));
    }

    let mut stats_html = String::new();
    for stat in &studio.proof_stats {
        stats_html.push_str(&format!(
            r#"
            <div class="cap-stat">
              <span class="cap-stat-val">{value}</span>
              <span class="cap-stat-lbl">{label}</span>
            </div>"#,
            value = escape(stat.value),
            label = escape(stat.label),
        ));
    }

    let mut capabilities_html = String::new();
    for (idx, cap) in studio.capabilities.iter().enumerate() {
        let mut links_html = String::new();
        for link in &cap.proof_links {
            let external = link.url.starts_with("http");
            if external {
                links_html.push_str(&format!(
                    r#"<a class="cap-proof-link" href="{url}" target="_blank" rel="noopener noreferrer">{label} <span aria-hidden="true">↗</span></a>"#,
                    url = escape(link.url),
                    label = escape(link.label),
                ));
            } else {
                links_html.push_str(&format!(
                    r#"<a class="cap-proof-link" href="{url}">{label} <span aria-hidden="true">→</span></a>"#,
                    url = escape(link.url),
                    label = escape(link.label),
                ));
            }
        }
        let delay = (idx % 4) * 80;
        capabilities_html.push_str(&format!(
            r#"
            <article class="cap-row" data-reveal="card" data-reveal-delay="{delay}">
              <div class="cap-row-num mono">{index}</div>
              <div class="cap-row-body">
                <h3>{title}</h3>
                <p class="cap-row-value">{value}</p>
                <p class="cap-row-evidence"><strong>Live evidence:</strong> {evidence}</p>
                <div class="cap-row-links">{links_html}</div>
              </div>
            </article>"#,
            index = escape(cap.index),
            title = escape(cap.title),
            value = escape(cap.business_value),
            evidence = escape(cap.evidence),
            links_html = links_html,
        ));
    }

    let mut engagements_html = String::new();
    for (idx, track) in studio.engagements.iter().enumerate() {
        let mut deliv_html = String::new();
        for item in &track.deliverables {
            deliv_html.push_str(&format!("<li>{}</li>", escape(item)));
        }
        let delay = idx * 90;
        let drawer_track_val = match track.index {
            "01" => "Custom Multi-Tenant SaaS",
            "02" => "Internal Operations & ERP",
            "03" => "White-Label Portal",
            _ => "Custom Software & System Integration",
        };
        engagements_html.push_str(&format!(
            r#"
          <article class="track-card" data-reveal="card" data-reveal-delay="{delay}">
            <div class="track-top">
              <span class="mono track-index">TRACK {index}</span>
            </div>
            <h3>{title}</h3>
            <p class="track-fit">{best_for}</p>
            <p class="track-summary">{summary}</p>
            <ul class="track-list">{deliv_html}</ul>
            <div class="track-footer">
              <button class="track-cta-btn mono" type="button" data-open-drawer data-track="{drawer_track}">Inquire About Track {index} <span aria-hidden="true">→</span></button>
            </div>
          </article>"#,
            index = escape(track.index),
            title = escape(track.title),
            best_for = escape(track.best_for),
            summary = escape(track.summary),
            deliv_html = deliv_html,
            drawer_track = escape(drawer_track_val),
        ));
    }

    let mut process_html = String::new();
    for (idx, phase) in studio.delivery_process.iter().enumerate() {
        let delay = idx * 80;
        process_html.push_str(&format!(
            r#"
          <div class="timeline-step" data-reveal="card" data-reveal-delay="{delay}">
            <span class="mono tl-num">{step}</span>
            <h4>{title}</h4>
            <p>{detail}</p>
          </div>"#,
            step = escape(phase.step),
            title = escape(phase.title),
            detail = escape(phase.detail),
        ));
    }

    let mut closing_cards = String::new();
    for (idx, product) in studio.products.iter().enumerate() {
        let delay = idx * 100;
        closing_cards.push_str(&format!(
            r#"
          <article class="launch-card" data-reveal="card" data-reveal-delay="{delay}">
            <div class="launch-top">
              <span class="mono launch-idx">{index} / {name_upper}</span>
              <span class="hs-live"><span class="hs-dot" aria-hidden="true"></span>PUBLIC</span>
            </div>
            <h3>{name}</h3>
            <p class="launch-cat">{category}</p>
            <p class="launch-summary">{tagline}</p>
            <div class="launch-actions">
              <a class="btn btn-light" href="{live_url}" target="_blank" rel="noopener noreferrer">{primary_label} <span aria-hidden="true">↗</span></a>
              <a class="btn btn-navy-outline" href="/work/{slug}">Case Study →</a>
            </div>
          </article>"#,
            index = escape(product.index),
            name_upper = escape(&product.name.to_uppercase()),
            name = escape(product.name),
            category = escape(product.category),
            tagline = escape(product.tagline),
            live_url = escape(product.primary_link.url),
            primary_label = escape(product.primary_link.label),
            slug = escape(product.slug),
        ));
    }

    let body = format!(
        r##"
    <section class="hero-navy">
      <div class="container">
        <div class="hero-content">
          <p class="hero-eyebrow mono">{hero_eyebrow}</p>
          <h1>{hero_headline}</h1>
          <p class="hero-lead">{hero_subheadline}</p>
          <div class="btn-row hero-actions">
            <button class="btn btn-cobalt" type="button" data-open-drawer>Start a Conversation <span aria-hidden="true">→</span></button>
            <a class="btn btn-navy-outline" href="#products">Explore Live Work <span aria-hidden="true">↓</span></a>
          </div>
        </div>

        <div class="hero-ledger" aria-label="Selected production systems">
          {hero_systems}
          <div class="hero-system-meta">
            <span class="mono hsm-label">DELIVERY SCOPE</span>
            <p class="hsm-val">End-to-End Delivery</p>
            <p class="hsm-sub">Architecture, UI/UX, deployment, and public docs.</p>
          </div>
        </div>
      </div>
    </section>

    <section class="section section--gallery" id="products">
      <div class="container">
        <div class="gallery-head" data-reveal>
          <div>
            <p class="eyebrow">SELECTED WORK · 01–02</p>
            <h2>Two live systems showing the caliber we build for clients.</h2>
          </div>
          <p class="gallery-lead">Whether you need a custom ERP, client portal, booking system, or internal web application, inspect two production platforms we engineered from database to deployment.</p>
        </div>

        <div class="plates-stack">
          {plates_html}
        </div>
      </div>
    </section>

    <section class="section section--white" id="capabilities">
      <div class="container cap-layout">
        <aside class="cap-aside" data-reveal>
          <p class="eyebrow">CAPABILITIES &amp; PROOF</p>
          <h2>Why businesses trust our engineering.</h2>
          <p class="cap-aside-copy">Instead of abstract claims, every capability on the right is backed by observable architecture running in Tactiq and CampusBento right now.</p>
          <div class="cap-stats-grid">
            {stats_html}
          </div>
        </aside>

        <div class="cap-list">
          {capabilities_html}
        </div>
      </div>
    </section>

    <section class="section section--alabaster" id="engagement">
      <div class="container">
        <div class="section-head" data-reveal>
          <p class="eyebrow">HOW WE WORK</p>
          <h2>Built for teams replacing fragile operational workflows.</h2>
          <p class="section-lead">Four engagement models covering new SaaS products, internal operations consolidation, white-label partner portals, and custom software or integrations.</p>
        </div>

        <div class="track-grid">
          {engagements_html}
        </div>

        <div class="timeline-band">
          <div class="timeline-head">
            <p class="eyebrow">DELIVERY APPROACH</p>
            <h3>Four structured phases from operational audit to production handoff</h3>
          </div>
          <div class="timeline-grid">
            {process_html}
          </div>
        </div>

        <div class="engagement-cta" data-reveal="card">
          <div class="engagement-cta-copy">
            <p class="mono engagement-cta-eyebrow">NEXT STEP</p>
            <h3>Need a custom web application, business system, or integration?</h3>
            <p>Share a short project brief or copy our direct email to start a scoped technical conversation.</p>
          </div>
          <button class="btn btn-cobalt" type="button" data-open-drawer>Start a Conversation</button>
        </div>
      </div>
    </section>

    <section class="closing-band">
      <div class="container">
        <div class="closing-top" data-reveal>
          <div class="closing-head">
            <p class="hero-eyebrow mono">DIRECT VERIFICATION</p>
            <h2>Evaluate our live work—or tell us what you need built.</h2>
            <p class="closing-lead">Both flagship platforms are publicly accessible without scheduling a call. Inspect either system below or send a project brief directly.</p>
          </div>
          <button class="btn btn-cobalt" type="button" data-open-drawer>Start a Conversation <span aria-hidden="true">→</span></button>
        </div>
        <div class="launch-grid">
          {closing_cards}
        </div>
      </div>
    </section>
"##,
        hero_eyebrow = escape(studio.eyebrow),
        hero_headline = escape(studio.headline),
        hero_subheadline = escape(studio.subheadline),
        hero_systems = hero_systems,
        plates_html = plates_html,
        stats_html = stats_html,
        capabilities_html = capabilities_html,
        engagements_html = engagements_html,
        process_html = process_html,
        closing_cards = closing_cards,
    );

    render_page(
        studio,
        &format!("{} — Business Software Portfolio", studio.name),
        studio.description,
        "home",
        &body,
    )
}

fn render_showcase_plate(
    product: &ProductCaseStudy,
    visual_html: &str,
    reverse_cls: &str,
) -> String {
    let mut highlights_html = String::new();
    for h in &product.highlights {
        highlights_html.push_str(&format!("<li>{}</li>", escape(h)));
    }

    let kpis: [(&str, &str); 3] = if product.slug == "tactiq" {
        [
            ("3", "Connected Apps"),
            ("4-Tier", "RBAC & Portal"),
            ("5", "Currencies (PHP–SGD)"),
        ]
    } else {
        [
            ("< 2.0s", "OMR Read Time"),
            ("3", "Public Live Demos"),
            ("A–Z", ".xlsx Gradebooks"),
        ]
    };
    let mut kpis_html = String::new();
    for (val, lbl) in kpis {
        kpis_html.push_str(&format!(
            r#"<div class="plate-kpi"><strong class="plate-kpi-val">{val}</strong><span class="plate-kpi-lbl">{lbl}</span></div>"#,
            val = escape(val),
            lbl = escape(lbl),
        ));
    }

    format!(
        r#"
        <article class="showcase-plate{reverse_cls}" id="product-{slug}" data-reveal="card">
          <div class="plate-info">
            <div class="plate-meta mono">
              <span class="plate-num">{index}</span>
              <span class="plate-sep" aria-hidden="true">/</span>
              <span>{category}</span>
            </div>
            <h3 class="plate-title">{name}</h3>
            <p class="plate-tagline">{tagline}</p>
            <p class="plate-summary">{summary}</p>

            <div class="plate-kpis" aria-label="{name} key specs">
              {kpis_html}
            </div>

            <div class="plate-outcome">
              <span class="mono outcome-lbl">BUSINESS PROBLEM</span>
              <p>{bottleneck}</p>
            </div>

            <ul class="plate-diffs" aria-label="{name} key differentiators">
              {highlights_html}
            </ul>

            <div class="plate-actions">
              <a class="btn btn-cobalt" href="{primary_url}" target="_blank" rel="noopener noreferrer">{primary_label} <span aria-hidden="true">↗</span></a>
              <a class="btn btn-secondary" href="/work/{slug}">Read Case Study <span aria-hidden="true">→</span></a>
              <a class="plate-text-link mono" href="{secondary_url}" target="_blank" rel="noopener noreferrer">{secondary_label} <span aria-hidden="true">↗</span></a>
            </div>
          </div>

          <div class="plate-stage" data-parallax="stage">
            {visual_html}
          </div>
        </article>"#,
        reverse_cls = reverse_cls,
        slug = escape(product.slug),
        index = escape(product.index),
        category = escape(product.category),
        name = escape(product.name),
        tagline = escape(product.tagline),
        summary = escape(product.summary),
        kpis_html = kpis_html,
        bottleneck = escape(product.bottleneck.first().copied().unwrap_or("")),
        highlights_html = highlights_html,
        primary_url = escape(product.primary_link.url),
        primary_label = escape(product.primary_link.label),
        secondary_url = escape(product.secondary_link.url),
        secondary_label = escape(product.secondary_link.label),
        visual_html = visual_html,
    )
}

/// Bespoke browser-framed visual mockup for Tactiq (dark slate app chrome).
fn render_tactiq_visual(product: &ProductCaseStudy) -> String {
    format!(
        r#"
        <div class="browser-frame browser-frame--dark" data-tab-group="tactiq" data-reveal="stage">
          <div class="bf-chrome bf-chrome--dark">
            <div class="bf-bar">
              <span class="bf-dots" aria-hidden="true"><i></i><i></i><i></i></span>
              <span class="bf-url mono">{host}</span>
              <span class="bf-badge mono">DARK UI</span>
            </div>
            <div class="bf-tabs bf-tabs--dark" role="tablist" aria-label="Tactiq showcase views">
              <button class="bf-tab is-active" type="button" role="tab" id="tq-btn-crm" aria-selected="true" aria-controls="tq-panel-crm" data-tab-target="tq-panel-crm">CRM Pipeline</button>
              <button class="bf-tab" type="button" role="tab" id="tq-btn-gantt" aria-selected="false" aria-controls="tq-panel-gantt" data-tab-target="tq-panel-gantt">Projects &amp; Gantt</button>
              <button class="bf-tab" type="button" role="tab" id="tq-btn-fin" aria-selected="false" aria-controls="tq-panel-fin" data-tab-target="tq-panel-fin">Finance &amp; Billing</button>
            </div>
          </div>

          <div class="bf-screen bf-screen--dark">
            <div class="tab-panel" role="tabpanel" id="tq-panel-crm" aria-labelledby="tq-btn-crm">
              <div class="mock-head">
                <div>
                  <span class="mock-kicker mono">SALES PIPELINE · PHP (₱)</span>
                  <h4 class="mock-title">6 active deals · ₱2.28M total</h4>
                </div>
                <span class="mock-pill mock-pill--green mono">Auto-sync → Projects</span>
              </div>

              <div class="kanban-grid">
                <div class="kb-col">
                  <div class="kb-head"><span>Qualification</span><span class="mono">₱420k</span></div>
                  <div class="kb-card">
                    <span class="kb-name">Discovery Scope</span>
                    <span class="kb-sub mono">2 open deals</span>
                  </div>
                </div>
                <div class="kb-col">
                  <div class="kb-head"><span>Proposal</span><span class="mono">₱650k</span></div>
                  <div class="kb-card">
                    <span class="kb-name">Retainer Quote</span>
                    <span class="kb-sub mono">Catalog linked</span>
                  </div>
                </div>
                <div class="kb-col">
                  <div class="kb-head"><span>Negotiation</span><span class="mono">₱310k</span></div>
                  <div class="kb-card">
                    <span class="kb-name">Phase 2 Terms</span>
                    <span class="kb-sub mono">Milestone plan</span>
                  </div>
                </div>
                <div class="kb-col kb-col--won">
                  <div class="kb-head"><span>Closed Won</span><span class="mono">₱900k</span></div>
                  <div class="kb-card kb-card--won">
                    <span class="kb-name">ERP Rollout</span>
                    <span class="kb-sub">Manila ColdChain</span>
                    <span class="kb-tag mono">Synced</span>
                  </div>
                </div>
              </div>

              <div class="mock-footer-bar mono">
                <span>TRIGGER</span>
                <span>deal-won:&lt;dealId&gt; → Project Budget + Draft Invoice</span>
              </div>
            </div>

            <div class="tab-panel" role="tabpanel" id="tq-panel-gantt" aria-labelledby="tq-btn-gantt" hidden>
              <div class="mock-head">
                <div>
                  <span class="mock-kicker mono">WEBSITE REDESIGN · 5 PHASES</span>
                  <h4 class="mock-title">42 tasks · 186h logged</h4>
                </div>
                <span class="mock-pill mock-pill--blue mono">62% Budget Used</span>
              </div>

              <div class="gantt-kpis">
                <div><span class="mono">MILESTONES</span><strong>68%</strong></div>
                <div><span class="mono">TO DO / ACTIVE</span><strong>12 / 9</strong></div>
                <div><span class="mono">REVIEW / DONE</span><strong>4 / 17</strong></div>
              </div>

              <div class="gantt-chart" aria-label="10-week project Gantt timeline">
                <div class="gantt-row">
                  <span class="gantt-lbl">Discovery</span>
                  <div class="gantt-track"><i class="gantt-bar gantt-bar--done" style="left:0%;width:22%"></i></div>
                </div>
                <div class="gantt-row">
                  <span class="gantt-lbl">UX &amp; Design</span>
                  <div class="gantt-track"><i class="gantt-bar gantt-bar--done" style="left:18%;width:26%"></i></div>
                </div>
                <div class="gantt-row">
                  <span class="gantt-lbl">Development</span>
                  <div class="gantt-track"><i class="gantt-bar gantt-bar--active" style="left:38%;width:38%"></i></div>
                </div>
                <div class="gantt-row">
                  <span class="gantt-lbl">QA &amp; UAT</span>
                  <div class="gantt-track"><i class="gantt-bar gantt-bar--warn" style="left:68%;width:20%"></i></div>
                </div>
                <div class="gantt-row">
                  <span class="gantt-lbl">Launch</span>
                  <div class="gantt-track"><i class="gantt-bar gantt-bar--muted" style="left:85%;width:15%"></i></div>
                </div>
              </div>

              <div class="mock-footer-bar mono">
                <span>APPROVALS</span>
                <span>Weekly timesheets &amp; rebillable expenses routed to Manager</span>
              </div>
            </div>

            <div class="tab-panel" role="tabpanel" id="tq-panel-fin" aria-labelledby="tq-btn-fin" hidden>
              <div class="mock-head">
                <div>
                  <span class="mock-kicker mono">FINANCE DASHBOARD · LIVE LEDGER</span>
                  <h4 class="mock-title">Receivables &amp; Invoice Lifecycle</h4>
                </div>
                <span class="mock-pill mock-pill--green mono">Multi-currency</span>
              </div>

              <div class="fin-kpis">
                <div class="fin-kpi">
                  <span class="mono">OUTSTANDING</span>
                  <strong>₱190,000</strong>
                </div>
                <div class="fin-kpi">
                  <span class="mono">PAID THIS MONTH</span>
                  <strong class="txt-mint">₱450,000</strong>
                </div>
                <div class="fin-kpi">
                  <span class="mono">NET CASH FLOW</span>
                  <strong class="txt-sky">+₱382,000</strong>
                </div>
              </div>

              <div class="inv-list">
                <div class="inv-row">
                  <span class="mono inv-id">INV-0042</span>
                  <span class="inv-desc">Milestone billing · settled</span>
                  <span class="inv-badge inv-paid mono">Paid</span>
                </div>
                <div class="inv-row">
                  <span class="mono inv-id">INV-0043</span>
                  <span class="inv-desc">Issued · payment tracked</span>
                  <span class="inv-badge inv-sent mono">Sent</span>
                </div>
                <div class="inv-row">
                  <span class="mono inv-id">INV-0044</span>
                  <span class="inv-desc">Past due · flagged in ledger</span>
                  <span class="inv-badge inv-overdue mono">Overdue</span>
                </div>
                <div class="inv-row">
                  <span class="mono inv-id">INV-0045</span>
                  <span class="inv-desc">Drafted from won deal</span>
                  <span class="inv-badge inv-draft mono">Draft</span>
                </div>
              </div>

              <div class="mock-footer-bar mono">
                <span>LIFECYCLE</span>
                <span>Quote → Draft → Sent → Partially Paid → Paid</span>
              </div>
            </div>
          </div>
        </div>"#,
        host = escape(product.primary_link.note),
    )
}

/// Bespoke browser-framed visual mockup for CampusBento (clean light institutional UI).
fn render_evalo_visual(product: &ProductCaseStudy) -> String {
    format!(
        r#"
        <div class="browser-frame browser-frame--light" data-tab-group="campusbento" data-reveal="stage">
          <div class="bf-chrome bf-chrome--light">
            <div class="bf-bar bf-bar--light">
              <span class="bf-dots bf-dots--light" aria-hidden="true"><i></i><i></i><i></i></span>
              <span class="bf-url bf-url--light mono">{host}</span>
              <span class="bf-badge bf-badge--light mono">WHITE-LABEL</span>
            </div>
            <div class="bf-tabs bf-tabs--light" role="tablist" aria-label="CampusBento showcase views">
              <button class="bf-tab is-active" type="button" role="tab" id="ev-btn-omr" aria-selected="true" aria-controls="ev-panel-omr" data-tab-target="ev-panel-omr">OMR Scanner</button>
              <button class="bf-tab" type="button" role="tab" id="ev-btn-proctor" aria-selected="false" aria-controls="ev-panel-proctor" data-tab-target="ev-panel-proctor">Live Proctor</button>
              <button class="bf-tab" type="button" role="tab" id="ev-btn-exam" aria-selected="false" aria-controls="ev-panel-exam" data-tab-target="ev-panel-exam">Exam &amp; Keys</button>
            </div>
          </div>

          <div class="bf-screen bf-screen--light">
            <div class="tab-panel" role="tabpanel" id="ev-panel-omr" aria-labelledby="ev-btn-omr">
              <div class="ev-omr-layout">
                <div class="omr-sheet" aria-label="Optical bubble sheet preview">
                  <div class="omr-sheet-head mono">
                    <span>ID · 01000123456</span>
                    <span>CS-201</span>
                  </div>
                  <div class="omr-row"><span class="mono">01</span><i class="b">A</i><i class="b is-fill">B</i><i class="b">C</i><i class="b">D</i><span class="omr-ok mono">OK</span></div>
                  <div class="omr-row"><span class="mono">02</span><i class="b">A</i><i class="b">B</i><i class="b is-fill">C</i><i class="b">D</i><span class="omr-ok mono">OK</span></div>
                  <div class="omr-row"><span class="mono">03</span><i class="b is-fill">A</i><i class="b">B</i><i class="b">C</i><i class="b">D</i><span class="omr-ok mono">OK</span></div>
                  <div class="omr-row"><span class="mono">04</span><i class="b">A</i><i class="b">B</i><i class="b">C</i><i class="b is-fill">D</i><span class="omr-ok mono">OK</span></div>
                  <div class="omr-row"><span class="mono">05</span><i class="b">A</i><i class="b is-override">B</i><i class="b">C</i><i class="b">D</i><span class="omr-edit mono">FIX</span></div>
                </div>

                <div class="omr-readout">
                  <span class="ev-kicker mono">OPTICAL DESKEW READ</span>
                  <div class="omr-big">&lt; 2.0s</div>
                  <p class="omr-sub">per printed bubble sheet</p>
                  <div class="omr-stat"><span>Score view</span><strong class="mono">Server-verified</strong></div>
                  <div class="omr-stat"><span>Override</span><strong class="mono">1-Click edit</strong></div>
                  <div class="omr-stat"><span>Gradebook</span><strong class="mono">A–Z .xlsx</strong></div>
                </div>
              </div>
              <div class="mock-footer-bar mock-footer-bar--light mono">
                <span>PIPELINE</span>
                <span>Camera / Batch Photo → Deskew → Override → A–Z Excel</span>
              </div>
            </div>

            <div class="tab-panel" role="tabpanel" id="ev-panel-proctor" aria-labelledby="ev-btn-proctor" hidden>
              <div class="ev-mock-head">
                <div>
                  <span class="ev-kicker mono">SECTION: CS-201 · PRE-FINAL LONG QUIZ</span>
                  <h4 class="ev-title">Present: 5 / 6 · 1 Absent · 2 Submitted</h4>
                </div>
                <span class="ev-chip mono">Lobby Locked</span>
              </div>

              <div class="roster-grid">
                <div class="r-card">
                  <div class="r-top"><span class="r-av">MS</span><span class="r-badge r-sub mono">Submitted</span></div>
                  <div class="r-name">Mia Santos</div>
                  <div class="r-id mono">0200-0001 · 84%</div>
                </div>
                <div class="r-card">
                  <div class="r-top"><span class="r-av">AC</span><span class="r-badge r-sub mono">Submitted</span></div>
                  <div class="r-name">Andrea Cruz</div>
                  <div class="r-id mono">0200-0002 · 42/50</div>
                </div>
                <div class="r-card">
                  <div class="r-top"><span class="r-av">KR</span><span class="r-badge r-take mono">Taking</span></div>
                  <div class="r-name">Kyla Reyes</div>
                  <div class="r-id mono">0200-0003 · Live</div>
                </div>
                <div class="r-card r-card--flag">
                  <div class="r-top"><span class="r-av r-av--flag">AR</span><span class="r-badge r-flag mono">Flagged (2)</span></div>
                  <div class="r-name">Alex Rivera</div>
                  <div class="r-id mono">0200-0004 · 2x Flag</div>
                </div>
                <div class="r-card">
                  <div class="r-top"><span class="r-av">DV</span><span class="r-badge r-wait mono">In Lobby</span></div>
                  <div class="r-name">Daniel Vega</div>
                  <div class="r-id mono">0200-0005 · Ready</div>
                </div>
                <div class="r-card r-card--abs">
                  <div class="r-top"><span class="r-av">JL</span><span class="r-badge r-abs mono">Absent</span></div>
                  <div class="r-name">Jordan Lee</div>
                  <div class="r-id mono">0200-0006 · 0/50</div>
                </div>
              </div>

              <div class="mock-footer-bar mock-footer-bar--light mono">
                <span>CONTROLS</span>
                <span>Lock Lobby · Pause Exam · End Exam · Export .xlsx</span>
              </div>
            </div>

            <div class="tab-panel" role="tabpanel" id="ev-panel-exam" aria-labelledby="ev-btn-exam" hidden>
              <div class="ev-mock-head">
                <div>
                  <span class="ev-kicker mono">LONG QUIZ 02 · PROCTORED DEMO</span>
                  <h4 class="ev-title">Dynamic Scrambling &amp; Answer Keys</h4>
                </div>
                <span class="ev-timer mono">15:00</span>
              </div>

              <div class="q-jump" aria-label="Question progress grid">
                <span class="q-num is-done mono">1</span>
                <span class="q-num is-cur mono">2</span>
                <span class="q-num mono">3</span>
                <span class="q-num mono">4</span>
                <span class="q-num mono">5</span>
                <span class="q-meta mono">Answered: 1 / 5 · Single-session lock</span>
              </div>

              <div class="q-choices">
                <div class="q-opt"><span class="mono">A</span><span>Shuffles display order only on client</span></div>
                <div class="q-opt is-key"><span class="mono">B</span><span>Scrambling with server-verified official key</span><em class="mono">KEY</em></div>
                <div class="q-opt"><span class="mono">C</span><span>Unverified browser-side final score</span></div>
                <div class="q-opt"><span class="mono">D</span><span>PDF handouts converted to 3D flashcards</span></div>
              </div>

              <div class="mock-footer-bar mock-footer-bar--light mono">
                <span>POST-EXAM</span>
                <span>Missed-Item Key Review + Study Circle Flashcards</span>
              </div>
            </div>
          </div>
        </div>"#,
        host = escape(product.primary_link.note),
    )
}
