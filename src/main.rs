mod mailer;
mod portfolio;
mod views;

use axum::{
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use portfolio::load_portfolio;
use serde::Deserialize;
use std::{env, fs, net::SocketAddr, path::Path};

#[derive(Debug, Deserialize)]
struct InquiryRequest {
    name: String,
    email: String,
    track: String,
    message: String,
}

const STYLES_CSS: &str = include_str!("../static/styles.css");
const APP_JS: &str = include_str!("../static/app.js");
const FAVICON_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none"><rect width="24" height="24" rx="4" fill="#0B1B34"/><rect x="5" y="6" width="5" height="12" fill="#FFFFFF"/><rect x="12" y="6" width="7" height="5" fill="#3B82F6"/><rect x="12" y="13" width="7" height="5" fill="#FFFFFF" opacity="0.45"/></svg>"##;

pub fn app() -> Router {
    Router::new()
        .route("/", get(home_handler))
        .route("/work/tactiq", get(tactiq_handler))
        .route("/work/campusbento", get(campusbento_handler))
        .route("/work/evalo", get(evalo_redirect_handler))
        .route(
            "/api/portfolio",
            get(api_portfolio_handler).options(cors_preflight_handler),
        )
        .route(
            "/api/inquiries",
            post(inquiry_handler).options(cors_preflight_handler),
        )
        .route(
            "/health",
            get(health_handler).options(cors_preflight_handler),
        )
        .route("/favicon.ico", get(favicon_handler))
        .route("/assets/styles.css", get(styles_handler))
        .route("/assets/app.js", get(script_handler))
        .fallback(not_found_handler)
}

fn cors_origin_for(request_origin: Option<&str>) -> Option<String> {
    let allowed = env::var("ALLOWED_ORIGINS").unwrap_or_else(|_| "*".to_string());
    let trimmed = allowed.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return Some("*".to_string());
    }
    let req = request_origin?.trim();
    trimmed
        .split(',')
        .map(|s| s.trim().trim_end_matches('/'))
        .find(|candidate| !candidate.is_empty() && *candidate == req.trim_end_matches('/'))
        .map(|s| s.to_string())
}

fn with_cors(mut resp: Response, request_origin: Option<&str>) -> Response {
    if let Some(origin) = cors_origin_for(request_origin) {
        let headers = resp.headers_mut();
        if let Ok(val) = HeaderValue::from_str(&origin) {
            headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, val);
        }
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            HeaderValue::from_static("GET, POST, OPTIONS"),
        );
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            HeaderValue::from_static("Content-Type"),
        );
        headers.insert(
            header::ACCESS_CONTROL_MAX_AGE,
            HeaderValue::from_static("86400"),
        );
        headers.insert(header::VARY, HeaderValue::from_static("Origin"));
    }
    resp
}

async fn cors_preflight_handler(req_headers: HeaderMap) -> Response {
    let origin = req_headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    with_cors(StatusCode::NO_CONTENT.into_response(), origin)
}

async fn home_handler() -> Html<String> {
    let studio = load_portfolio();
    Html(views::home::render_home(&studio))
}

async fn tactiq_handler() -> Response {
    render_case_study_route("tactiq")
}

async fn campusbento_handler() -> Response {
    render_case_study_route("campusbento")
}

async fn evalo_redirect_handler() -> Redirect {
    Redirect::permanent("/work/campusbento")
}

fn render_case_study_route(slug: &str) -> Response {
    let studio = load_portfolio();
    let Some(product) = studio.products.iter().find(|p| p.slug == slug) else {
        return (StatusCode::NOT_FOUND, Html(views::layout::render_not_found(&studio)))
            .into_response();
    };
    let Some(sibling) = studio.products.iter().find(|p| p.slug != slug) else {
        return (StatusCode::NOT_FOUND, Html(views::layout::render_not_found(&studio)))
            .into_response();
    };
    Html(views::case_study::render_case_study(&studio, product, sibling)).into_response()
}

async fn api_portfolio_handler(req_headers: HeaderMap) -> Response {
    let origin = req_headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    with_cors(Json(load_portfolio()).into_response(), origin)
}

async fn inquiry_handler(
    req_headers: HeaderMap,
    Json(payload): Json<InquiryRequest>,
) -> Response {
    let origin = req_headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    let name = payload.name.trim();
    let email = payload.email.trim();
    let track = payload.track.trim();
    let message = payload.message.trim();

    if name.is_empty() || email.is_empty() || message.is_empty() {
        return with_cors(
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "status": "error",
                    "error": "Name, work email, and project brief are required."
                })),
            )
                .into_response(),
            origin,
        );
    }

    if !email.contains('@') || !email.contains('.') {
        return with_cors(
            (
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({
                    "status": "error",
                    "error": "Please enter a valid work email address."
                })),
            )
                .into_response(),
            origin,
        );
    }

    let effective_track = if track.is_empty() {
        "Custom Multi-Tenant SaaS"
    } else {
        track
    };

    match mailer::forward_inquiry(name, email, effective_track, message).await {
        Ok(delivery) => with_cors(
            (
                StatusCode::CREATED,
                Json(serde_json::json!({
                    "status": "received",
                    "track": effective_track,
                    "reply_to": email,
                    "delivery": delivery.as_str(),
                })),
            )
                .into_response(),
            origin,
        ),
        Err(err) => {
            eprintln!("[inquiry:error] {err}");
            with_cors(
                (
                    StatusCode::BAD_GATEWAY,
                    Json(serde_json::json!({
                        "status": "error",
                        "error": "Could not deliver inquiry right now. Please copy the direct email above."
                    })),
                )
                    .into_response(),
                origin,
            )
        }
    }
}

async fn health_handler(req_headers: HeaderMap) -> Response {
    let origin = req_headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    let studio = load_portfolio();
    with_cors(
        Json(serde_json::json!({
            "status": "ok",
            "service": "business-profile",
            "products": studio.products.len(),
        }))
        .into_response(),
        origin,
    )
}

async fn favicon_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "image/svg+xml"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        FAVICON_SVG,
    )
        .into_response()
}

async fn styles_handler() -> Response {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        STYLES_CSS,
    )
        .into_response()
}

async fn script_handler() -> Response {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
        ],
        APP_JS,
    )
        .into_response()
}

async fn not_found_handler() -> Response {
    let studio = load_portfolio();
    (
        StatusCode::NOT_FOUND,
        Html(views::layout::render_not_found(&studio)),
    )
        .into_response()
}

pub fn export_static(out_dir: &Path) -> std::io::Result<()> {
    let studio = load_portfolio();
    let tactiq = &studio.products[0];
    let campusbento = &studio.products[1];

    fs::create_dir_all(out_dir.join("work/tactiq"))?;
    fs::create_dir_all(out_dir.join("work/campusbento"))?;
    fs::create_dir_all(out_dir.join("assets"))?;
    fs::create_dir_all(out_dir.join("api"))?;

    fs::write(out_dir.join("index.html"), views::home::render_home(&studio))?;
    fs::write(
        out_dir.join("work/tactiq/index.html"),
        views::case_study::render_case_study(&studio, tactiq, campusbento),
    )?;
    fs::write(
        out_dir.join("work/campusbento/index.html"),
        views::case_study::render_case_study(&studio, campusbento, tactiq),
    )?;
    fs::write(
        out_dir.join("404.html"),
        views::layout::render_not_found(&studio),
    )?;
    fs::write(out_dir.join("favicon.ico"), FAVICON_SVG)?;
    fs::write(out_dir.join("assets/styles.css"), STYLES_CSS)?;
    fs::write(out_dir.join("assets/app.js"), APP_JS)?;
    fs::write(
        out_dir.join("_redirects"),
        "/api/portfolio /api/portfolio.json 200\n/work/evalo /work/campusbento 301\n",
    )?;
    fs::write(
        out_dir.join("_headers"),
        "/*\n  X-Content-Type-Options: nosniff\n  X-Frame-Options: DENY\n  Referrer-Policy: strict-origin-when-cross-origin\n",
    )?;

    let json = serde_json::to_string_pretty(&studio)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(out_dir.join("api/portfolio.json"), json)?;

    Ok(())
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--export") {
        let Some(dir) = args.get(pos + 1) else {
            eprintln!("Usage: business-profile --export <output-directory>");
            std::process::exit(2);
        };
        if let Err(err) = export_static(Path::new(dir)) {
            eprintln!("Static export failed: {err}");
            std::process::exit(1);
        }
        println!("Exported static portfolio to {dir}");
        return;
    }

    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    let default_host = if env::var("PORT").is_ok() {
        "0.0.0.0"
    } else {
        "127.0.0.1"
    };
    let host = env::var("HOST").unwrap_or_else(|_| default_host.to_string());
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], port)));

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    println!("Miterline Systems portfolio listening on http://{addr}");
    axum::serve(listener, app())
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server exited with error");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn get_response(uri: &str) -> (StatusCode, String, String) {
        let resp = app()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = resp.status();
        let content_type = resp
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        (status, content_type, String::from_utf8(body.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn home_page_contains_verified_live_links_and_no_placeholders() {
        let (status, ct, body) = get_response("/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(ct.contains("text/html"));
        assert!(body.contains("Miterline Systems"));
        assert!(body.contains("Start a Conversation"));
        assert!(body.contains("id=\"contact-drawer\""));
        assert!(body.contains("data-copy-email="));
        assert!(body.contains("DELIVERY SCOPE"));
        assert!(body.contains("End-to-End Delivery"));
        assert!(body.contains("Four engagement models"));
        assert!(body.contains("TRACK 04"));
        assert!(body.contains("Custom Software &amp; System Integration"));
        assert!(body.contains("Inquire About Track 04"));
        assert!(body.contains("id=\"inquiry-confirmation\""));
        assert!(body.contains("Send Another Brief"));
        assert!(body.contains("0 CONSOLE ERRORS"));
        assert!(body.contains("Idempotent deal-won handoff"));
        assert!(body.contains("5 currencies (PHP–SGD) + ⌘K search"));
        assert!(body.contains("11-digit Student ID + A–Z .xlsx exports"));
        assert!(body.contains("https://tactiq-web.onrender.com/"));
        assert!(body.contains("https://tactiq-web.onrender.com/docs"));
        assert!(body.contains("https://campus-bento.pages.dev/platform"));
        assert!(body.contains("https://campus-bento.pages.dev/platform#demo"));
        // Verify simplified header nav omits redundant product links
        let nav_start = body.find("<nav class=\"site-nav\"").unwrap();
        let nav_end = body[nav_start..].find("</nav>").unwrap() + nav_start;
        let nav_slice = &body[nav_start..nav_end];
        assert!(nav_slice.contains(">Work<"));
        assert!(nav_slice.contains(">Capabilities<"));
        assert!(nav_slice.contains(">Approach<"));
        assert!(!nav_slice.contains(">Tactiq<"));
        assert!(!nav_slice.contains(">CampusBento<"));
        // Guard against linking bare root tenant gateway for CampusBento
        assert!(!body.contains("href=\"https://campus-bento.pages.dev/\""));
        assert!(!body.contains("href=\"https://campus-bento.pages.dev\""));
        assert!(!body.contains("evalo-ph.pages.dev"));
        // Guard against placeholder contact details
        assert!(!body.contains("example.com"));
        assert!(!body.contains("mailto:"));
        assert!(!body.contains("Lorem ipsum"));
    }

    #[tokio::test]
    async fn inquiry_endpoint_validates_and_accepts_briefs() {
        let valid = Request::builder()
            .method("POST")
            .uri("/api/inquiries")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::ORIGIN, "https://business-profile.pages.dev")
            .body(Body::from(
                r#"{"name":"Alex Cruz","email":"alex@firm.ph","track":"Custom Software & System Integration","message":"Need legacy API integration."}"#,
            ))
            .unwrap();
        let resp = app().oneshot(valid).await.unwrap();
        assert_eq!(resp.status(), StatusCode::CREATED);
        assert!(resp
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));
        let body_bytes = resp.into_body().collect().await.unwrap().to_bytes();
        let parsed: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();
        assert_eq!(parsed["track"], "Custom Software & System Integration");
        assert_eq!(parsed["reply_to"], "alex@firm.ph");

        let preflight = Request::builder()
            .method("OPTIONS")
            .uri("/api/inquiries")
            .header(header::ORIGIN, "https://business-profile.pages.dev")
            .body(Body::empty())
            .unwrap();
        let pf_resp = app().oneshot(preflight).await.unwrap();
        assert_eq!(pf_resp.status(), StatusCode::NO_CONTENT);
        assert!(pf_resp
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));
        assert!(pf_resp
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_METHODS));

        let portfolio_req = Request::builder()
            .method("GET")
            .uri("/api/portfolio")
            .header(header::ORIGIN, "https://business-profile.pages.dev")
            .body(Body::empty())
            .unwrap();
        let port_resp = app().oneshot(portfolio_req).await.unwrap();
        assert_eq!(port_resp.status(), StatusCode::OK);
        assert!(port_resp
            .headers()
            .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));

        let invalid = Request::builder()
            .method("POST")
            .uri("/api/inquiries")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"name":"","email":"not-an-email","track":"","message":""}"#,
            ))
            .unwrap();
        let resp = app().oneshot(invalid).await.unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn case_study_routes_and_assets_work() {
        let (status, _, tactiq_body) = get_response("/work/tactiq").await;
        assert_eq!(status, StatusCode::OK);
        assert!(tactiq_body.contains("deal-won:&lt;dealId&gt;"));
        assert!(tactiq_body.contains("/work/campusbento"));

        let (status, _, cb_body) = get_response("/work/campusbento").await;
        assert_eq!(status, StatusCode::OK);
        assert!(cb_body.contains("OMR Bubble Scanner"));
        assert!(cb_body.contains("11-digit"));
        assert!(cb_body.contains("/work/tactiq"));

        let (status, _, _) = get_response("/work/evalo").await;
        assert_eq!(status, StatusCode::PERMANENT_REDIRECT);

        let (status, css_ct, css_body) = get_response("/assets/styles.css").await;
        assert_eq!(status, StatusCode::OK);
        assert!(css_ct.contains("text/css"));
        assert!(css_body.contains("--navy"));

        let (status, js_ct, js_body) = get_response("/assets/app.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(js_ct.contains("application/javascript"));
        assert!(js_body.contains("data-tab-group"));
    }

    #[tokio::test]
    async fn api_health_and_404_routes_work() {
        let (status, ct, json_body) = get_response("/api/portfolio").await;
        assert_eq!(status, StatusCode::OK);
        assert!(ct.contains("application/json"));
        let parsed: serde_json::Value = serde_json::from_str(&json_body).unwrap();
        assert_eq!(parsed["products"].as_array().unwrap().len(), 2);

        let (status, _, health_body) = get_response("/health").await;
        assert_eq!(status, StatusCode::OK);
        assert!(health_body.contains("\"status\":\"ok\""));

        let (status, fav_ct, fav_body) = get_response("/favicon.ico").await;
        assert_eq!(status, StatusCode::OK);
        assert!(fav_ct.contains("image/svg+xml"));
        assert!(fav_body.contains("<svg"));

        let (status, _, nf_body) = get_response("/does-not-exist").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(nf_body.contains("Page not found"));
    }

    #[test]
    fn html_escaping_handles_special_chars() {
        assert_eq!(
            views::html::escape("<script>\"'&"),
            "&lt;script&gt;&quot;&#x27;&amp;"
        );
    }

    #[test]
    fn inquiry_email_formatter_sets_subject_reply_to_and_escapes_html() {
        let formatted = mailer::format_inquiry_email(
            "Alex Cruz",
            "alex@firm.ph",
            "Custom Software & System Integration",
            "Need <script> & API integration",
            "inquiries@miterlinesystems.com",
            "Miterline Systems <inquiries@miterlinesystems.com>",
        );
        assert_eq!(
            formatted.subject,
            "[Inquiry · Custom Software & System Integration] Alex Cruz"
        );
        assert_eq!(formatted.reply_to, "alex@firm.ph");
        assert_eq!(formatted.to, "inquiries@miterlinesystems.com");
        assert!(formatted.text_body.contains("Engagement Track: Custom Software & System Integration"));
        assert!(formatted.html_body.contains("&lt;script&gt; &amp; API integration"));
        assert!(!formatted.html_body.contains("<script>"));
    }

    #[test]
    fn static_export_writes_expected_files() {
        let tmp_dir = env::temp_dir().join(format!("bp_export_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        export_static(&tmp_dir).unwrap();

        for rel in [
            "index.html",
            "work/tactiq/index.html",
            "work/campusbento/index.html",
            "404.html",
            "favicon.ico",
            "assets/styles.css",
            "assets/app.js",
            "api/portfolio.json",
            "_redirects",
            "_headers",
        ] {
            let path = tmp_dir.join(rel);
            assert!(path.exists(), "missing exported file: {rel}");
            assert!(fs::metadata(path).unwrap().len() > 0);
        }

        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
