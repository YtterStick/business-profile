use crate::portfolio::{ProductCaseStudy, StudioProfile};
use crate::views::html::escape;
use crate::views::layout::render_page;

pub fn render_case_study(
    studio: &StudioProfile,
    product: &ProductCaseStudy,
    sibling: &ProductCaseStudy,
) -> String {
    let mut stack_html = String::new();
    for item in &product.stack {
        stack_html.push_str(&format!(r#"<li class="navy-chip">{}</li>"#, escape(item)));
    }

    let mut bottleneck_paras = String::new();
    for p in &product.bottleneck {
        bottleneck_paras.push_str(&format!("<p>{}</p>", escape(p)));
    }

    let mut system_paras = String::new();
    for p in &product.system_design {
        system_paras.push_str(&format!("<p>{}</p>", escape(p)));
    }

    let mut segments_html = String::new();
    for s in &product.target_segments {
        segments_html.push_str(&format!("<li>{}</li>", escape(s)));
    }

    let mut workflow_html = String::new();
    for (idx, step) in product.workflow.iter().enumerate() {
        let delay = idx * 80;
        workflow_html.push_str(&format!(
            r#"
            <article class="wf-card" data-reveal="card" data-reveal-delay="{delay}">
              <div class="wf-top">
                <span class="mono wf-num">{step}</span>
                <span class="mono wf-stage">{stage}</span>
              </div>
              <h3>{title}</h3>
              <p>{detail}</p>
            </article>"#,
            step = escape(step.step),
            stage = escape(step.stage),
            title = escape(step.title),
            detail = escape(step.detail),
        ));
    }

    let mut modules_html = String::new();
    for (idx, m) in product.modules.iter().enumerate() {
        let delay = (idx % 3) * 90;
        modules_html.push_str(&format!(
            r#"
            <article class="module-card" data-reveal="card" data-reveal-delay="{delay}">
              <p class="mono module-code">{code}</p>
              <h3>{name}</h3>
              <p class="module-summary">{summary}</p>
              <p class="module-effect"><strong>Outcome:</strong> {effect}</p>
            </article>"#,
            code = escape(m.code),
            name = escape(m.name),
            summary = escape(m.summary),
            effect = escape(m.business_effect),
        ));
    }

    let mut roles_html = String::new();
    for role in &product.roles {
        roles_html.push_str(&format!(
            r#"
            <tr>
              <td class="td-role">{role}</td>
              <td class="td-scope mono">{scope}</td>
              <td>{perms}</td>
            </tr>"#,
            role = escape(role.role),
            scope = escape(role.scope),
            perms = escape(role.permissions),
        ));
    }

    let mut arch_html = String::new();
    for item in &product.architecture_facts {
        arch_html.push_str(&format!("<li>{}</li>", escape(item)));
    }

    let mut security_html = String::new();
    for item in &product.security_notes {
        security_html.push_str(&format!("<li>{}</li>", escape(item)));
    }

    let mut loc_html = String::new();
    for item in &product.localization {
        loc_html.push_str(&format!("<li>{}</li>", escape(item)));
    }

    let body = format!(
        r#"
    <section class="case-hero--navy">
      <div class="container">
        <nav class="breadcrumb mono" aria-label="Breadcrumb">
          <a href="/">← Portfolio</a>
          <span aria-hidden="true">/</span>
          <span>Case Study {index}</span>
          <span aria-hidden="true">/</span>
          <span>{name}</span>
        </nav>

        <div class="case-hero-grid">
          <div>
            <div class="case-status-line">
              <span class="hero-eyebrow mono">{category}</span>
              <span class="hs-live"><span class="hs-dot" aria-hidden="true"></span>{status}</span>
            </div>
            <h1>{name}</h1>
            <p class="case-tagline">{tagline}</p>
            <p class="hero-lead">{summary}</p>
            <div class="btn-row hero-actions">
              <a class="btn btn-cobalt" href="{primary_url}" target="_blank" rel="noopener noreferrer">{primary_label} <span aria-hidden="true">↗</span></a>
              <a class="btn btn-navy-outline" href="{secondary_url}" target="_blank" rel="noopener noreferrer">{secondary_label} <span aria-hidden="true">↗</span></a>
            </div>
          </div>

          <aside class="case-meta-card">
            <p class="mono case-meta-lbl">DEPLOYMENT PROFILE</p>
            <p class="case-deploy-line">{deployment}</p>
            <ul class="navy-chip-list">{stack_html}</ul>
            <p class="mono case-meta-lbl case-verify-label">LIVE VERIFICATION</p>
            <p class="case-verify-text">{verification_note}</p>
          </aside>
        </div>
      </div>
    </section>

    <section class="section section--white">
      <div class="container brief-grid">
        <article class="brief-panel" data-reveal="card">
          <p class="eyebrow">01 · THE OPERATIONAL BOTTLENECK</p>
          <h2>{bottleneck_title}</h2>
          <div class="prose">{bottleneck_paras}</div>
          <p class="mono mini-label brief-sub-label">TARGET OPERATORS &amp; BUYERS</p>
          <ul class="plain-list">{segments_html}</ul>
        </article>

        <article class="brief-panel brief-panel--accent" data-reveal="card" data-reveal-delay="90">
          <p class="eyebrow">02 · THE ENGINEERED SYSTEM</p>
          <h2>{system_title}</h2>
          <div class="prose">{system_paras}</div>
          <p class="mono mini-label brief-sub-label">ARCHITECTURE HIGHLIGHTS</p>
          <ul class="plain-list">{arch_html}</ul>
        </article>
      </div>
    </section>

    <section class="section section--alabaster">
      <div class="container">
        <div class="section-head">
          <p class="eyebrow">END-TO-END FLOW</p>
          <h2>How {name} runs in practice.</h2>
        </div>
        <div class="wf-grid">
          {workflow_html}
        </div>
      </div>
    </section>

    <section class="section section--white">
      <div class="container">
        <div class="section-head">
          <p class="eyebrow">SUBSYSTEMS</p>
          <h2>Core modules and business impact.</h2>
        </div>
        <div class="module-grid">
          {modules_html}
        </div>
      </div>
    </section>

    <section class="section section--alabaster">
      <div class="container">
        <div class="section-head">
          <p class="eyebrow">ACCESS GOVERNANCE</p>
          <h2>Roles, permissions, and tenant boundaries.</h2>
        </div>
        <div class="table-wrap" data-reveal="card">
          <table class="roles-table">
            <thead>
              <tr>
                <th>Role</th>
                <th>Scope</th>
                <th>Responsibilities &amp; Access Boundaries</th>
              </tr>
            </thead>
            <tbody>
              {roles_html}
            </tbody>
          </table>
        </div>

        <div class="profile-cols">
          <div class="profile-col" data-reveal="card">
            <p class="mono mini-label">SECURITY &amp; RELIABILITY</p>
            <ul class="plain-list">{security_html}</ul>
          </div>
          <div class="profile-col" data-reveal="card" data-reveal-delay="90">
            <p class="mono mini-label">REGIONAL &amp; OPERATIONAL FIT</p>
            <ul class="plain-list">{loc_html}</ul>
          </div>
        </div>
      </div>
    </section>

    <section class="section section--white sibling-band">
      <div class="container">
        <div class="engagement-cta case-cta" data-reveal="card">
          <div class="engagement-cta-copy">
            <p class="mono engagement-cta-eyebrow">CUSTOM BUILD</p>
            <h3>Need a system like {name} built for your organization?</h3>
            <p>Tell us about your workflow, users, or existing tools and we’ll scope a practical architecture.</p>
          </div>
          <button class="btn btn-cobalt" type="button" data-open-drawer>Start a Conversation <span aria-hidden="true">→</span></button>
        </div>

        <div class="sibling-card" data-reveal="card">
          <div>
            <p class="eyebrow">NEXT CASE STUDY</p>
            <h2>{sib_name}</h2>
            <p class="section-lead">{sib_cat} — {sib_summary}</p>
          </div>
          <div class="btn-row">
            <a class="btn btn-cobalt" href="/work/{sib_slug}">Read {sib_name} Case Study <span aria-hidden="true">→</span></a>
            <a class="btn btn-secondary" href="{sib_url}" target="_blank" rel="noopener noreferrer">Open Live <span aria-hidden="true">↗</span></a>
          </div>
        </div>
      </div>
    </section>
"#,
        index = escape(product.index),
        name = escape(product.name),
        category = escape(product.category),
        status = escape(product.status),
        tagline = escape(product.tagline),
        summary = escape(product.summary),
        primary_url = escape(product.primary_link.url),
        primary_label = escape(product.primary_link.label),
        secondary_url = escape(product.secondary_link.url),
        secondary_label = escape(product.secondary_link.label),
        deployment = escape(product.deployment),
        stack_html = stack_html,
        verification_note = escape(product.verification_note),
        bottleneck_title = escape(product.bottleneck_title),
        bottleneck_paras = bottleneck_paras,
        segments_html = segments_html,
        system_title = escape(product.system_title),
        system_paras = system_paras,
        arch_html = arch_html,
        workflow_html = workflow_html,
        modules_html = modules_html,
        roles_html = roles_html,
        security_html = security_html,
        loc_html = loc_html,
        sib_name = escape(sibling.name),
        sib_cat = escape(sibling.category),
        sib_summary = escape(sibling.summary),
        sib_slug = escape(sibling.slug),
        sib_url = escape(sibling.primary_link.url),
    );

    render_page(
        studio,
        &format!("{} Case Study — {}", product.name, studio.name),
        product.summary,
        product.slug,
        &body,
    )
}
