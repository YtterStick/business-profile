use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct StudioProfile {
    pub name: &'static str,
    pub contact_email: &'static str,
    pub eyebrow: &'static str,
    pub headline: &'static str,
    pub subheadline: &'static str,
    pub description: &'static str,
    pub footer_note: &'static str,
    pub proof_stats: Vec<ProofStat>,
    pub products: Vec<ProductCaseStudy>,
    pub capabilities: Vec<CapabilityPillar>,
    pub engagements: Vec<EngagementTrack>,
    pub delivery_process: Vec<DeliveryPhase>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProofStat {
    pub value: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct LinkRef {
    pub label: &'static str,
    pub url: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabMetric {
    pub label: &'static str,
    pub value: &'static str,
    pub hint: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct TabRow {
    pub primary: &'static str,
    pub secondary: &'static str,
    pub meta: &'static str,
    pub status: &'static str,
    /// Visual tone token: "positive" | "active" | "warning" | "neutral" | "alert"
    pub tone: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct InteractiveTab {
    pub id: &'static str,
    pub label: &'static str,
    pub eyebrow: &'static str,
    pub heading: &'static str,
    pub caption: &'static str,
    pub metrics: Vec<TabMetric>,
    pub row_heading_left: &'static str,
    pub row_heading_right: &'static str,
    pub rows: Vec<TabRow>,
    pub footer_chain: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ModuleSpec {
    pub code: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub business_effect: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkflowStep {
    pub step: &'static str,
    pub stage: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoleAccess {
    pub role: &'static str,
    pub scope: &'static str,
    pub permissions: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProductCaseStudy {
    pub index: &'static str,
    pub slug: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub status: &'static str,
    pub tagline: &'static str,
    pub summary: &'static str,
    pub deployment: &'static str,
    pub stack: Vec<&'static str>,
    pub highlights: Vec<&'static str>,
    pub primary_link: LinkRef,
    pub secondary_link: LinkRef,
    pub bottleneck_title: &'static str,
    pub bottleneck: Vec<&'static str>,
    pub system_title: &'static str,
    pub system_design: Vec<&'static str>,
    pub target_segments: Vec<&'static str>,
    pub architecture_facts: Vec<&'static str>,
    pub security_notes: Vec<&'static str>,
    pub localization: Vec<&'static str>,
    pub verification_note: &'static str,
    pub tabs: Vec<InteractiveTab>,
    pub workflow: Vec<WorkflowStep>,
    pub modules: Vec<ModuleSpec>,
    pub roles: Vec<RoleAccess>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CapabilityPillar {
    pub index: &'static str,
    pub title: &'static str,
    pub business_value: &'static str,
    pub evidence: &'static str,
    pub proof_links: Vec<LinkRef>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EngagementTrack {
    pub index: &'static str,
    pub title: &'static str,
    pub best_for: &'static str,
    pub summary: &'static str,
    pub deliverables: Vec<&'static str>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeliveryPhase {
    pub step: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
}

/// Central studio & product dossier. Update branding, products, or links here.
pub fn load_portfolio() -> StudioProfile {
    StudioProfile {
        name: "Miterline Systems",
        contact_email: "inquiries@miterlinesystems.com",
        eyebrow: "CUSTOM BUSINESS SOFTWARE · WEB APPLICATIONS · INTERNAL SYSTEMS",
        headline: "Custom Software Built for How Your Business Runs.",
        subheadline: "Miterline Systems designs, engineers, and ships custom web applications, internal operational systems, and integrations tailored to your exact workflow. Below are two live production systems we engineered end to end.",
        description: "Miterline Systems — Custom business software, internal operational platforms, and white-label web applications. Makers of Tactiq and CampusBento.",
        footer_note: "Miterline Systems — custom software engineering powered by Rust & Axum. Every showcase links directly to a live production deployment.",
        proof_stats: vec![
            ProofStat {
                value: "2",
                label: "Live production platforms",
                detail: "Publicly deployed multi-tenant SaaS products you can verify directly.",
            },
            ProofStat {
                value: "0",
                label: "Console or runtime errors",
                detail: "Observed across inspected public pages, docs, and interactive demos.",
            },
            ProofStat {
                value: "End-to-End",
                label: "Full product delivery",
                detail: "Data architecture, RBAC, automations, interface craft, and docs.",
            },
            ProofStat {
                value: "PH & Global",
                label: "Regional defaults built in",
                detail: "Native PHP (₱) & multi-currency, GMT+8, and 11-digit School IDs.",
            },
        ],
        products: vec![build_tactiq(), build_campusbento()],
        capabilities: vec![
            CapabilityPillar {
                index: "01",
                title: "Multi-Tenant & White-Label Architecture",
                business_value: "Onboard new organizations, departments, or client workspaces onto one codebase while keeping every tenant's data, branding, and URLs strictly isolated.",
                evidence: "Tactiq isolates teams under /<workspace-slug>/crm|finance|projects namespaces with unlimited workspaces per account. CampusBento provisions white-label school portals under /p/[slug] and custom subdomains with per-tenant logos and ID prefixes.",
                proof_links: vec![
                    LinkRef {
                        label: "Inspect Tactiq",
                        url: "/work/tactiq",
                        note: "Workspace isolation",
                    },
                    LinkRef {
                        label: "Inspect CampusBento",
                        url: "/work/campusbento",
                        note: "White-label portals",
                    },
                ],
            },
            CapabilityPillar {
                index: "02",
                title: "Workflow Automation & Data Integrity",
                business_value: "Eliminate duplicate entries, missed hand-offs, and tampered records by enforcing state transitions and calculations on the server.",
                evidence: "Tactiq uses idempotent deal-won:<dealId> automation keys so reopening and reclosing a deal never creates duplicate projects or invoices. CampusBento scrambles quiz choices dynamically while computing authoritative scores strictly server-side.",
                proof_links: vec![
                    LinkRef {
                        label: "Tactiq Docs",
                        url: "https://tactiq-web.onrender.com/docs",
                        note: "External public docs",
                    },
                    LinkRef {
                        label: "CampusBento Demo",
                        url: "https://campus-bento.pages.dev/platform#demo",
                        note: "External interactive preview",
                    },
                ],
            },
            CapabilityPillar {
                index: "03",
                title: "High-Trust Operational Interfaces",
                business_value: "Staff adopt software faster when complex daily work—scanning sheets, proctoring rooms, triaging deals, approving timesheets—feels fast, calm, and legible.",
                evidence: "CampusBento pairs live camera OMR scanning (< 2.0s per sheet with 1-click overrides) with real-time proctor telemetry and fullscreen focus-exit locks. Tactiq pairs ⌘K global cross-app search with Kanban, Gantt timelines, and keyboard-accessible previews.",
                proof_links: vec![
                    LinkRef {
                        label: "CampusBento Live Platform",
                        url: "https://campus-bento.pages.dev/platform",
                        note: "External",
                    },
                ],
            },
            CapabilityPillar {
                index: "04",
                title: "Built for Philippine & Regional Reality",
                business_value: "Software fails in practice when it ignores local identifiers, currencies, academic calendars, or spreadsheet export habits.",
                evidence: "Tactiq defaults to PHP (₱) and Asia/Manila (GMT+8) alongside USD, EUR, GBP, and SGD with CSV migration from Excel, Trello, or Jira. CampusBento supports 11-digit Student IDs, Philippine academic quiz workflows, and A–Z surname-sorted .xlsx gradebooks.",
                proof_links: vec![
                    LinkRef {
                        label: "Tactiq Live App",
                        url: "https://tactiq-web.onrender.com/",
                        note: "External",
                    },
                    LinkRef {
                        label: "CampusBento Case Study",
                        url: "/work/campusbento",
                        note: "Internal",
                    },
                ],
            },
        ],
        engagements: vec![
            EngagementTrack {
                index: "01",
                title: "Custom Multi-Tenant SaaS Builds",
                best_for: "Founders and operators turning a repeatable workflow into a scalable product.",
                summary: "We design the shared database schema, tenant boundaries, authentication, billing or quota logic, core workflows, and operator documentation so the product is ready for real organizations from day one.",
                deliverables: vec![
                    "Tenant-isolated data model & RBAC permissions",
                    "Production web interface with light/dark ergonomics",
                    "Core workflow automations & audit logging",
                    "Public onboarding documentation & deployment setup",
                ],
            },
            EngagementTrack {
                index: "02",
                title: "Internal Operations & ERP Consolidation",
                best_for: "Agencies, consultancies, schools, and service firms outgrowing disconnected tools.",
                summary: "We replace fragile spreadsheet hand-offs with a single unified workspace connecting intake, execution, approvals, and reporting—with CSV imports and clean .xlsx exports where teams still need them.",
                deliverables: vec![
                    "Process mapping from current spreadsheets & tools",
                    "Role-scoped dashboards for leadership, managers, and staff",
                    "Automated cross-department hand-offs & approvals",
                    "Clean Excel / CSV migration and export pipelines",
                ],
            },
            EngagementTrack {
                index: "03",
                title: "White-Label Portals & Client Systems",
                best_for: "Institutions and B2B groups delivering branded experiences to multiple partners or campuses.",
                summary: "One maintained engineering platform configured per partner with custom slugs, logos, ID rules, and isolated single sign-on—lowering long-term maintenance cost while protecting client trust.",
                deliverables: vec![
                    "Per-tenant /p/[slug] or subdomain routing",
                    "Google OAuth 2.0 & organization ID sign-in",
                    "Single-session protection & security response headers",
                    "Branded exports and read-only partner or student views",
                ],
            },
            EngagementTrack {
                index: "04",
                title: "Custom Software & System Integration",
                best_for: "Teams needing a bespoke application, new features, or work on an existing system.",
                summary: "Whether you're starting from scratch or extending software you already run, we adapt to your stack and build around your exact workflow without forcing a rigid template.",
                deliverables: vec![
                    "Bespoke web applications built to your exact requirements",
                    "Feature additions, refactors, and legacy system modernization",
                    "Third-party API, payment, and internal tool integrations",
                    "Clean handoff with documentation and deployment support",
                ],
            },
        ],
        delivery_process: vec![
            DeliveryPhase {
                step: "01",
                title: "Operational Audit & Data Model",
                detail: "Map real roles, edge cases, approval gates, and failure modes before writing interface code. Lock down tenant boundaries and authoritative state transitions early.",
            },
            DeliveryPhase {
                step: "02",
                title: "Core Workflow Slice",
                detail: "Ship the primary end-to-end transaction first (e.g., deal close to invoice, or sheet scan to verified gradebook) inside a working deployed environment.",
            },
            DeliveryPhase {
                step: "03",
                title: "Operational Controls & Telemetry",
                detail: "Add RBAC enforcement, audit trails, idempotent automations, exports, keyboard navigation, and recovery overrides so non-technical staff stay unblocked.",
            },
            DeliveryPhase {
                step: "04",
                title: "Hardening & Documentation",
                detail: "Verify zero console/runtime errors, tighten browser security headers, write clear public or internal guides, and hand off clean operational ownership.",
            },
        ],
    }
}

fn build_tactiq() -> ProductCaseStudy {
    ProductCaseStudy {
        index: "01",
        slug: "tactiq",
        name: "Tactiq",
        category: "Business Operating System · B2B SaaS",
        status: "LIVE IN PRODUCTION",
        tagline: "Plan it. Track it. Bill it.",
        summary: "A unified multi-tenant operating system combining CRM, Finance & Billing, and Project Delivery on a single shared data model—eliminating spreadsheet hand-offs between sales, delivery, and accounting.",
        deployment: "Render · Next.js App Router · Tailwind CSS v4",
        stack: vec![
            "Next.js App Router",
            "Tailwind CSS v4",
            "Radix UI / shadcn/ui",
            "Render Hosting",
        ],
        highlights: vec![
            "Idempotent deal-won handoff",
            "4-tier RBAC + Client Portal",
            "5 currencies (PHP–SGD) + ⌘K search",
        ],
        primary_link: LinkRef {
            label: "Open Live App",
            url: "https://tactiq-web.onrender.com/",
            note: "tactiq-web.onrender.com",
        },
        secondary_link: LinkRef {
            label: "Read Public Docs",
            url: "https://tactiq-web.onrender.com/docs",
            note: "10 public help guides",
        },
        bottleneck_title: "Disconnected sales, delivery, and billing tools leak margin.",
        bottleneck: vec![
            "Agencies, software consultancies, and service firms routinely manage deals in one tool, tasks in another, timesheets in a spreadsheet, and invoices in accounting software.",
            "Every closed deal requires manual re-keying of client names, budgets, and scopes—introducing stale leadership reporting, unbilled hours, and duplicate records.",
        ],
        system_title: "One shared database from first call to final paid invoice.",
        system_design: vec![
            "Tactiq unifies CRM, Finance, and Projects inside tenant-isolated workspace namespaces (/<workspace-slug>/crm|finance|projects) so every record shares live context.",
            "Moving a deal to Closed Won runs idempotent automation keyed by deal-won:<dealId>, spinning up a funded delivery project (from a configurable blueprint) and a linked draft invoice with zero duplicates.",
        ],
        target_segments: vec![
            "Digital & Creative Agencies (proposals, retainers, milestone billing)",
            "IT & Software Consultancies (sprints, issue tracking, developer timesheets)",
            "Engineering & Service Firms (multi-phase deliverables, progress billing)",
            "Growing SMEs & Freelance Teams (replacing fragmented chat/task/invoice tools)",
        ],
        architecture_facts: vec![
            "Single shared data model linking Companies, Contacts, Deals, Projects, Timesheets, Expenses, and Invoices.",
            "Idempotent automation keys (deal-won:<dealId>) prevent duplicate records if a deal is reopened and reclosed.",
            "Configurable Project Blueprints (e.g., Website build, Monthly retainer) accelerate standardized delivery.",
            "Global ⌘K / Ctrl+K suite search spanning clients, deals, projects, tasks, and invoices.",
            "Multiple workspaces per account with dedicated tenant isolation.",
            "All core CRM, Finance, and Projects modules enabled out of the box—no paywalled module splits.",
        ],
        security_notes: vec![
            "Google OAuth and work email + password onboarding.",
            "Encrypted at rest with daily backups and change audit trails on workflow automations.",
            "Strict 4-tier RBAC separating internal workspace records from scoped Client Portal visibility.",
        ],
        localization: vec![
            "Default currency PHP (₱) with native USD ($), EUR (€), GBP (£), and SGD (S$) support.",
            "Asia/Manila (GMT+8) timezone defaults tailored for Philippine and regional teams.",
            "CSV data import paths from Excel, Trello, or Jira.",
        ],
        verification_note: "Public landing page, interactive CRM/Finance/Projects preview, all 10 /docs/* guides, and auth flows were inspected live with 0 console errors and 0 failed network requests.",
        tabs: vec![
            InteractiveTab {
                id: "tactiq-crm",
                label: "CRM Pipeline",
                eyebrow: "PREVIEW DATA · /your-workspace/crm",
                heading: "Weighted Sales Pipeline & Automated Handoff",
                caption: "Deal figures mirror Tactiq's live public interactive workspace preview in PHP (₱).",
                metrics: vec![
                    TabMetric {
                        label: "Active Deals",
                        value: "6",
                        hint: "Across 4 stages",
                    },
                    TabMetric {
                        label: "Total Pipeline",
                        value: "₱2.28M",
                        hint: "Weighted forecast",
                    },
                    TabMetric {
                        label: "Won Trigger",
                        value: "Auto-sync",
                        hint: "Spawns Project + Invoice",
                    },
                ],
                row_heading_left: "Pipeline Stage / Featured Deal",
                row_heading_right: "Stage Value",
                rows: vec![
                    TabRow {
                        primary: "Qualification",
                        secondary: "Discovery & scope fit scoring",
                        meta: "₱420k",
                        status: "Open",
                        tone: "neutral",
                    },
                    TabRow {
                        primary: "Proposal",
                        secondary: "Scoped quotes from catalog items",
                        meta: "₱650k",
                        status: "Open",
                        tone: "active",
                    },
                    TabRow {
                        primary: "Negotiation",
                        secondary: "Commercial terms & milestone schedule",
                        meta: "₱310k",
                        status: "Active",
                        tone: "warning",
                    },
                    TabRow {
                        primary: "Closed Won · ERP Rollout",
                        secondary: "Manila ColdChain (deal-won:<dealId>)",
                        meta: "₱900k",
                        status: "Synced → Projects",
                        tone: "positive",
                    },
                ],
                footer_chain: "Companies & Contacts  →  Weighted Pipeline  →  Idempotent Project & Draft Invoice",
            },
            InteractiveTab {
                id: "tactiq-projects",
                label: "Projects & Gantt",
                eyebrow: "PREVIEW DATA · /your-workspace/projects",
                heading: "Website Redesign · Delivery Execution",
                caption: "Structured phases, Kanban + Gantt views, issue tracking, and approved time logs.",
                metrics: vec![
                    TabMetric {
                        label: "Milestones",
                        value: "68%",
                        hint: "5 phases · 42 tasks",
                    },
                    TabMetric {
                        label: "Budget Used",
                        value: "62%",
                        hint: "Live burn vs. deal value",
                    },
                    TabMetric {
                        label: "Time Logged",
                        value: "186h",
                        hint: "Manager approval queue",
                    },
                ],
                row_heading_left: "Kanban & Phase Breakdown",
                row_heading_right: "Count",
                rows: vec![
                    TabRow {
                        primary: "To Do",
                        secondary: "Backlog & upcoming sprint deliverables",
                        meta: "12 tasks",
                        status: "Queued",
                        tone: "neutral",
                    },
                    TabRow {
                        primary: "In Progress",
                        secondary: "Active tasks & separate issue tracking",
                        meta: "9 tasks",
                        status: "Active",
                        tone: "active",
                    },
                    TabRow {
                        primary: "In Review",
                        secondary: "Pending manager or client sign-off",
                        meta: "4 tasks",
                        status: "Review",
                        tone: "warning",
                    },
                    TabRow {
                        primary: "Done",
                        secondary: "Completed across Discovery to Launch",
                        meta: "17 tasks",
                        status: "Verified",
                        tone: "positive",
                    },
                ],
                footer_chain: "Discovery  →  UX & Design  →  Development  →  QA & UAT  →  Launch",
            },
            InteractiveTab {
                id: "tactiq-finance",
                label: "Finance & Billing",
                eyebrow: "PREVIEW DATA · /your-workspace/finance",
                heading: "Receivables, Invoice Lifecycle & Cash Flow",
                caption: "Quotes convert to sequential invoices with partial payments and rebillable expenses.",
                metrics: vec![
                    TabMetric {
                        label: "Outstanding",
                        value: "₱190,000",
                        hint: "Open receivables",
                    },
                    TabMetric {
                        label: "Paid This Month",
                        value: "₱450,000",
                        hint: "Settled collections",
                    },
                    TabMetric {
                        label: "Net Cash Flow",
                        value: "+₱382,000",
                        hint: "Back-linked to deals",
                    },
                ],
                row_heading_left: "Recent Invoice Ledger",
                row_heading_right: "Lifecycle",
                rows: vec![
                    TabRow {
                        primary: "INV-0042",
                        secondary: "Linked delivery milestone settled",
                        meta: "Ledger synced",
                        status: "Paid",
                        tone: "positive",
                    },
                    TabRow {
                        primary: "INV-0043",
                        secondary: "Issued to client with payment tracking",
                        meta: "Awaiting payment",
                        status: "Sent",
                        tone: "active",
                    },
                    TabRow {
                        primary: "INV-0044",
                        secondary: "Past due date flagged in dashboard",
                        meta: "Follow-up",
                        status: "Overdue",
                        tone: "alert",
                    },
                    TabRow {
                        primary: "INV-0045",
                        secondary: "Auto-drafted from won deal / expenses",
                        meta: "Ready to review",
                        status: "Draft",
                        tone: "neutral",
                    },
                ],
                footer_chain: "Draft  →  Sent  →  Partially Paid  →  Paid  (or Overdue / Void)",
            },
        ],
        workflow: vec![
            WorkflowStep {
                step: "01",
                stage: "CRM",
                title: "Close a deal once",
                detail: "Move an opportunity to Closed Won. Deal value, client entity, and account owner are captured once inside the shared schema.",
            },
            WorkflowStep {
                step: "02",
                stage: "AUTOMATION",
                title: "Generate project & budget safely",
                detail: "An idempotent trigger (deal-won:<dealId>) spins up the delivery project from a selected blueprint using the deal value as budget—no duplicates on reopen.",
            },
            WorkflowStep {
                step: "03",
                stage: "PROJECTS",
                title: "Track milestones, hours & expenses",
                detail: "Teams work phases across Kanban and Gantt, resolve tracked issues, and submit weekly timesheets and rebillable expenses for manager approval.",
            },
            WorkflowStep {
                step: "04",
                stage: "FINANCE",
                title: "Review, send & reconcile invoice",
                detail: "The linked draft invoice reflects approved work, tracks full or partial payments in the ledger, and stays back-linked to both project and originating deal.",
            },
        ],
        modules: vec![
            ModuleSpec {
                code: "CRM · 01",
                name: "Deals Pipeline",
                summary: "Drag opportunities across Open, Closed Won, and Closed Lost stages with probability weights and column forecast totals.",
                business_effect: "Clear revenue visibility without manual forecast sheets.",
            },
            ModuleSpec {
                code: "CRM · 02",
                name: "Companies & Contacts",
                summary: "Unified directory linking stakeholder records to active deals, delivery projects, and billing history.",
                business_effect: "Zero lost client context across sales-to-delivery handoff.",
            },
            ModuleSpec {
                code: "FIN · 01",
                name: "Quotes & Sequential Invoices",
                summary: "Build quotes from a standardized product/service catalog and convert directly into tracked invoices.",
                business_effect: "Faster billing turnaround and accurate invoice numbering.",
            },
            ModuleSpec {
                code: "FIN · 02",
                name: "Payments & Rebillable Expenses",
                summary: "Record partial or full client payments automatically and bundle selected project expenses into a single invoice.",
                business_effect: "Protects margin by capturing pass-through costs before close.",
            },
            ModuleSpec {
                code: "PRJ · 01",
                name: "Phases, Kanban & Gantt",
                summary: "Plan dependencies, milestones, and deliverables across timeline and board views with separate issue tracking.",
                business_effect: "Keeps delivery schedules and budget burn aligned.",
            },
            ModuleSpec {
                code: "PRJ · 02",
                name: "Time Logs, Chat & Audit Trail",
                summary: "Capture billable vs. non-billable hours with weekly approvals, project chat channels, and notification-backed automation logs.",
                business_effect: "Traceable approvals and accountable team collaboration.",
            },
        ],
        roles: vec![
            RoleAccess {
                role: "Administrator",
                scope: "Full workspace",
                permissions: "Configures workspace, invites members, manages roles, sets currency/timezone, and views cross-app reporting.",
            },
            RoleAccess {
                role: "Manager",
                scope: "Delivery & approvals",
                permissions: "Plans phases and milestones, assigns tasks, approves timesheets and expenses, and monitors budget burn.",
            },
            RoleAccess {
                role: "Employee",
                scope: "Assigned work",
                permissions: "Executes assigned tasks, logs billable/non-billable hours, participates in project chat, and submits weekly timesheets.",
            },
            RoleAccess {
                role: "Client",
                scope: "Client Portal (shared only)",
                permissions: "Views explicitly shared projects and deliverables without exposing internal margins, chats, or other accounts.",
            },
        ],
    }
}

fn build_campusbento() -> ProductCaseStudy {
    ProductCaseStudy {
        index: "02",
        slug: "campusbento",
        name: "CampusBento",
        category: "White-Label Assessment SaaS · EdTech",
        status: "LIVE IN PRODUCTION",
        tagline: "All-in-One Classroom Assessment & Study Portal",
        summary: "A multi-tenant, white-label classroom assessment and student review portal unifying under-2-second paper OMR bubble-sheet scanning, fullscreen proctored online exam lobbies, server-verified answer keys, Study Studio flashcards, and A–Z Excel gradebooks.",
        deployment: "Cloudflare Pages · Next.js App Router (Turbopack) · Tailwind CSS v4",
        stack: vec![
            "Next.js App Router (Turbopack)",
            "Tailwind CSS v4",
            "Framer Motion",
            "Cloudflare Pages",
        ],
        highlights: vec![
            "< 2.0s optical OMR grading",
            "Fullscreen proctored exam lobbies",
            "11-digit Student ID + A–Z .xlsx exports",
        ],
        primary_link: LinkRef {
            label: "Open Live Platform",
            url: "https://campus-bento.pages.dev/platform",
            note: "campus-bento.pages.dev/platform",
        },
        secondary_link: LinkRef {
            label: "Try Interactive Demo",
            url: "https://campus-bento.pages.dev/platform#demo",
            note: "No login required",
        },
        bottleneck_title: "Frequent quizzes create grading burnout and exam integrity risk.",
        bottleneck: vec![
            "Schools and instructors running regular activities, long quizzes, and midterms spend hours manually checking paper bubble sheets and sorting spreadsheets alphabetically before submitting grades.",
            "Moving exams online solves paper checking only to introduce tab-switching, latecomer disruption, multi-tab sessions, and opaque post-exam score disputes.",
        ],
        system_title: "Hybrid paper-and-online assessment under each school's own brand.",
        system_design: vec![
            "CampusBento gives every school a white-label portal (/p/[slug] or custom subdomain) with its own logo, portal name, and 11-digit ID prefix.",
            "Instructors grade printed sheets via camera or batch photo OMR in under 2 seconds with 1-click overrides, run locked fullscreen online exams with focus-exit strike telemetry, and export alphabetically sorted .xlsx gradebooks in one click.",
        ],
        target_segments: vec![
            "Administrators, Deans, Principals & School Heads (white-label tenant & ID governance)",
            "Faculty & Instructors (rapid OMR grading, live proctoring, A–Z gradebook exports)",
            "Students (SSO/ID access, transparent answer-key review, Study Circle flashcards)",
        ],
        architecture_facts: vec![
            "Multi-tenant white-label school routing (/p/[slug] and custom subdomains) with branded portal configuration.",
            "Perspective-deskewing OMR scanner reads shaded bubbles from live cameras or uploaded batch photos in < 2.0s per sheet.",
            "Dynamic choice scrambling randomizes A–D per student while keeping server-side grading strictly authoritative.",
            "Single-session tab conflict protection prevents duplicate concurrent student exam sessions.",
            "Three no-login interactive UI sandboxes embedded directly at /platform#demo (Exam Runner, Builder, Proctor Monitor).",
            "Study Studio converts lecture PDFs into interactive flip-ready 3D flashcards shareable across Study Circles.",
        ],
        security_notes: vec![
            "HTTP headers verified on deployment: permissions-policy: camera=(self), x-frame-options: DENY, x-content-type-options: nosniff.",
            "Tenant-isolated Google OAuth 2.0 and 11-digit School ID authentication with single-session enforcement.",
            "Proctor telemetry tracks focus-exit (alt-tab) strikes, supports latecomer lobby locking, pause/end controls, and retake authorization.",
        ],
        localization: vec![
            "Built around Philippine higher-ed and secondary school workflows: activities, long quizzes, pre-finals, midterms, and reviewers.",
            "Configurable 11-digit Student ID format (e.g., 01000123456) and CSV roster imports.",
            "One-click A–Z surname-sorted .xlsx class gradebooks matching institutional submission habits.",
        ],
        verification_note: "Public platform showcase, all 3 interactive demos, light/dark modes, /login, and /register were verified live with 0 console errors and 0 failed network requests.",
        tabs: vec![
            InteractiveTab {
                id: "evalo-omr",
                label: "OMR Bubble Scanner",
                eyebrow: "OPTICS · < 2S PER SHEET",
                heading: "Perspective-Deskewed Optical Grading",
                caption: "Designed to remove late-night manual checking for frequent printed quizzes and midterms.",
                metrics: vec![
                    TabMetric {
                        label: "Read Time",
                        value: "< 2.0s",
                        hint: "Per printed sheet",
                    },
                    TabMetric {
                        label: "Score View",
                        value: "100%",
                        hint: "Server-verified, read-only",
                    },
                    TabMetric {
                        label: "Export Format",
                        value: "A–Z .xlsx",
                        hint: "Surname-sorted workbook",
                    },
                ],
                row_heading_left: "Optical Pipeline Stage",
                row_heading_right: "Capability",
                rows: vec![
                    TabRow {
                        primary: "Capture",
                        secondary: "Live camera stream (camera=(self)) or batch photo upload",
                        meta: "Mobile & desktop",
                        status: "Ready",
                        tone: "active",
                    },
                    TabRow {
                        primary: "Deskew & Detect",
                        secondary: "Perspective correction reads shaded bubble marks accurately",
                        meta: "< 2.0s / sheet",
                        status: "Verified",
                        tone: "positive",
                    },
                    TabRow {
                        primary: "Teacher Override",
                        secondary: "1-click manual mark correction before publishing scores",
                        meta: "Human-in-loop",
                        status: "Editable",
                        tone: "warning",
                    },
                    TabRow {
                        primary: "Key Review & Export",
                        secondary: "Answered + blank items shown with official keys; A–Z .xlsx out",
                        meta: "IDs & remarks",
                        status: "Published",
                        tone: "positive",
                    },
                ],
                footer_chain: "Camera / Batch Photo  →  Deskew & Bubble Read  →  1-Click Override  →  A–Z .xlsx",
            },
            InteractiveTab {
                id: "evalo-proctor",
                label: "Proctor Monitor",
                eyebrow: "PREVIEW DATA · SECTION: CS-201",
                heading: "Pre-Final Long Quiz · Live Lobby Monitor",
                caption: "Sample roster telemetry directly mirroring CampusBento's public /platform#demo monitor.",
                metrics: vec![
                    TabMetric {
                        label: "Present",
                        value: "5 / 6",
                        hint: "1 marked Absent",
                    },
                    TabMetric {
                        label: "Active / Waiting",
                        value: "1 / 1",
                        hint: "1 Taking · 1 In Lobby",
                    },
                    TabMetric {
                        label: "Submitted",
                        value: "2",
                        hint: "1 Flagged (2 strikes)",
                    },
                ],
                row_heading_left: "Live Controls & Student Telemetry",
                row_heading_right: "State",
                rows: vec![
                    TabRow {
                        primary: "Submitted Roster",
                        secondary: "Sample scores displayed (e.g., 42 / 50 · 84%) with Answers view",
                        meta: "2 students",
                        status: "Submitted",
                        tone: "positive",
                    },
                    TabRow {
                        primary: "Focus-Exit Telemetry",
                        secondary: "Automatic alt-tab strike counter with Allow Retake action",
                        meta: "1 student",
                        status: "Flagged (2)",
                        tone: "alert",
                    },
                    TabRow {
                        primary: "Active Exam Session",
                        secondary: "Single-session lock against duplicate browser tabs",
                        meta: "1 student",
                        status: "Taking",
                        tone: "active",
                    },
                    TabRow {
                        primary: "Lobby Governance",
                        secondary: "Refresh · Lock Lobby · Pause Exam · End Exam · Copy Grades",
                        meta: "1 ready / 1 absent",
                        status: "Guard Armed",
                        tone: "warning",
                    },
                ],
                footer_chain: "In Lobby  →  Lock Against Latecomers  →  Live Strike Monitor  →  Export Excel",
            },
            InteractiveTab {
                id: "evalo-exam",
                label: "Exam Builder & Runner",
                eyebrow: "DEMO RUNNER · PROCTORED · 15:00",
                heading: "Dynamic Answer Keys & Distraction-Free Exams",
                caption: "Both the instructor builder and fullscreen student runner are testable publicly.",
                metrics: vec![
                    TabMetric {
                        label: "Demo Quiz",
                        value: "5 items",
                        hint: "CS-201 · Long Quiz 02",
                    },
                    TabMetric {
                        label: "Scrambling",
                        value: "Dynamic",
                        hint: "Shuffles 1–N & A–D safely",
                    },
                    TabMetric {
                        label: "Auth Model",
                        value: "Google SSO",
                        hint: "+ 11-digit School ID",
                    },
                ],
                row_heading_left: "Assessment Subsystem",
                row_heading_right: "Guarantee",
                rows: vec![
                    TabRow {
                        primary: "Question & Key Builder",
                        secondary: "All / Missing / Ready filters, jump grid, optional reviewer hints",
                        meta: "A–D key badges",
                        status: "Builder",
                        tone: "active",
                    },
                    TabRow {
                        primary: "Dynamic Choice Scrambling",
                        secondary: "Randomizes choices per student; grading stays server-verified",
                        meta: "Zero drift",
                        status: "Authoritative",
                        tone: "positive",
                    },
                    TabRow {
                        primary: "Fullscreen Student Runner",
                        secondary: "Countdown timer, auto-submit on expiry, progress jump grid",
                        meta: "Strike locked",
                        status: "Proctored",
                        tone: "warning",
                    },
                    TabRow {
                        primary: "Study Studio & Flashcards",
                        secondary: "Converts lecture PDFs into flip cards shared in Study Circles",
                        meta: "Peer review",
                        status: "Studio Active",
                        tone: "neutral",
                    },
                ],
                footer_chain: "Build Key  →  Shuffle Per Student  →  Proctored Attempt  →  Missed-Item Review",
            },
        ],
        workflow: vec![
            WorkflowStep {
                step: "01",
                stage: "TENANT SETUP",
                title: "Provision a white-label school portal",
                detail: "Deans or school heads register a branded portal (/p/[slug] or subdomain), upload logos, configure 11-digit ID prefixes, and import student directories via CSV.",
            },
            WorkflowStep {
                step: "02",
                stage: "ASSESSMENT",
                title: "Run paper OMR or proctored online exams",
                detail: "Faculty scan bubble sheets in under 2 seconds with 1-click overrides, or launch timed, scrambled online exam lobbies locked against latecomers and tab-switching.",
            },
            WorkflowStep {
                step: "03",
                stage: "VERIFICATION",
                title: "Publish server-verified review keys",
                detail: "Students see read-only server-verified scores alongside both answered and blank items paired with official answer keys and optional reviewer hints.",
            },
            WorkflowStep {
                step: "04",
                stage: "EXPORT & STUDY",
                title: "Export A–Z Excel & build flashcards",
                detail: "Instructors download alphabetically sorted .xlsx gradebooks with IDs, attendance, percentages, and remarks while students convert handouts into shared 3D flashcard decks.",
            },
        ],
        modules: vec![
            ModuleSpec {
                code: "OPTICS · <2S",
                name: "OMR Bubble Scanner",
                summary: "Perspective deskewing reads shaded bubble marks from live cameras or batch uploads with one-click manual overrides.",
                business_effect: "Turns hours of manual quiz checking into minutes.",
            },
            ModuleSpec {
                code: "GUARD · ARMED",
                name: "Proctored Exam Lobbies",
                summary: "Real-time attendance splits, latecomer lobby locking, pause/end controls, and automatic focus-exit strike telemetry.",
                business_effect: "Protects assessment integrity across remote and lab exams.",
            },
            ModuleSpec {
                code: "REVIEW · OPEN",
                name: "Missed-Item Answer Keys",
                summary: "Side-by-side post-exam transparency showing answered and unanswered items next to the teacher's official key.",
                business_effect: "Reduces grade disputes and accelerates feedback loops.",
            },
            ModuleSpec {
                code: "STUDIO · ACTIVE",
                name: "Study Studio & 3D Flashcards",
                summary: "Transforms lecture PDFs into interactive flip cards and multi-select Study Circle reviewer broadcasts.",
                business_effect: "Extends platform value beyond exam day into daily review.",
            },
            ModuleSpec {
                code: "EXPORT · READY",
                name: "Sorted Excel Gradebooks",
                summary: "One-click A–Z surname-sorted .xlsx workbooks containing Student IDs, attendance, scores, percentages, and remarks.",
                business_effect: "Eliminates repetitive gradebook formatting before deadlines.",
            },
            ModuleSpec {
                code: "SSO · VERIFIED",
                name: "Google OAuth & 11-Digit ID Login",
                summary: "Tenant-isolated authentication with single-session tab conflict protection and institutional role enforcement.",
                business_effect: "Keeps school directories clean and prevents multi-tab abuse.",
            },
        ],
        roles: vec![
            RoleAccess {
                role: "Deans, Principals & Admins",
                scope: "White-label governance",
                permissions: "Manages custom portal URLs (/p/[slug]), branding, ID prefixes, CSV directory imports, 11-digit Student ID rules, and campus roles.",
            },
            RoleAccess {
                role: "Faculty / Instructors",
                scope: "Classroom productivity",
                permissions: "Builds rosters via directory search or join codes, scans OMR sheets with overrides, locks/proctors lobbies, and exports A–Z .xlsx gradebooks.",
            },
            RoleAccess {
                role: "Students",
                scope: "Transparent learning",
                permissions: "Signs in with Google OAuth or 11-digit School ID, completes distraction-free exams, reviews missed-item keys, and shares Study Circle flashcards.",
            },
        ],
    }
}
