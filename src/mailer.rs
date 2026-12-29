use crate::views::html::escape;
use serde_json::json;
use std::env;

const DEFAULT_TO_EMAIL: &str = "inquiries@oursoftwarestudio.dev";
const DEFAULT_FROM_EMAIL: &str = "Our Software Studio <inquiries@oursoftwarestudio.dev>";
const DEFAULT_RESEND_URL: &str = "https://api.resend.com/emails";
const DEFAULT_POSTMARK_URL: &str = "https://api.postmarkapp.com/email";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormattedInquiryEmail {
    pub to: String,
    pub from: String,
    pub reply_to: String,
    pub subject: String,
    pub text_body: String,
    pub html_body: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryMethod {
    Resend,
    Postmark,
    Logged,
}

impl DeliveryMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            DeliveryMethod::Resend => "resend",
            DeliveryMethod::Postmark => "postmark",
            DeliveryMethod::Logged => "logged",
        }
    }
}

pub fn format_inquiry_email(
    name: &str,
    email: &str,
    track: &str,
    message: &str,
    to: &str,
    from: &str,
) -> FormattedInquiryEmail {
    let subject = format!("[Inquiry · {}] {}", track, name);
    let text_body = format!(
        "New project brief received via Our Software Studio\n\n\
         Name: {name}\n\
         Work Email: {email}\n\
         Engagement Track: {track}\n\n\
         Project Brief:\n\
         {message}\n\n\
         ---\n\
         Reply directly to this email to respond to {email}."
    );

    let html_body = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<body style="margin:0;padding:24px;background:#F4F6F9;color:#0F172A;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;line-height:1.55;">
  <table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:600px;margin:0 auto;background:#FFFFFF;border:1px solid #CBD5E1;">
    <tr>
      <td style="padding:20px 24px;background:#0B1B34;color:#FFFFFF;">
        <div style="font-size:11px;letter-spacing:0.12em;text-transform:uppercase;color:#93C5FD;font-family:monospace;">DIRECT INQUIRY</div>
        <div style="font-size:20px;font-weight:700;margin-top:6px;">{esc_track}</div>
      </td>
    </tr>
    <tr>
      <td style="padding:24px;">
        <table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="border-collapse:collapse;font-size:14px;">
          <tr>
            <td style="padding:8px 0;color:#475569;width:140px;border-bottom:1px solid #E2E8F0;"><strong>Name</strong></td>
            <td style="padding:8px 0;color:#0F172A;border-bottom:1px solid #E2E8F0;">{esc_name}</td>
          </tr>
          <tr>
            <td style="padding:8px 0;color:#475569;border-bottom:1px solid #E2E8F0;"><strong>Work Email</strong></td>
            <td style="padding:8px 0;color:#0F172A;border-bottom:1px solid #E2E8F0;">{esc_email}</td>
          </tr>
          <tr>
            <td style="padding:8px 0;color:#475569;border-bottom:1px solid #E2E8F0;"><strong>Engagement Track</strong></td>
            <td style="padding:8px 0;color:#0F172A;border-bottom:1px solid #E2E8F0;">{esc_track}</td>
          </tr>
        </table>
        <div style="margin-top:20px;">
          <div style="font-size:11px;letter-spacing:0.12em;text-transform:uppercase;color:#475569;font-family:monospace;margin-bottom:8px;">PROJECT BRIEF</div>
          <div style="padding:14px 16px;background:#F4F6F9;border:1px solid #E2E8F0;border-left:3px solid #1D4ED8;font-size:14px;color:#0F172A;white-space:pre-wrap;">{esc_message}</div>
        </div>
        <p style="margin:20px 0 0;font-size:12px;color:#64748B;">Reply directly to this email to reach {esc_email}.</p>
      </td>
    </tr>
  </table>
</body>
</html>"#,
        esc_name = escape(name),
        esc_email = escape(email),
        esc_track = escape(track),
        esc_message = escape(message),
    );

    FormattedInquiryEmail {
        to: to.to_string(),
        from: from.to_string(),
        reply_to: email.to_string(),
        subject,
        text_body,
        html_body,
    }
}

pub async fn forward_inquiry(
    name: &str,
    email: &str,
    track: &str,
    message: &str,
) -> Result<DeliveryMethod, String> {
    let to = env::var("INQUIRY_TO_EMAIL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_TO_EMAIL.to_string());
    let from = env::var("INQUIRY_FROM_EMAIL")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_FROM_EMAIL.to_string());

    let formatted = format_inquiry_email(name, email, track, message, &to, &from);

    if let Ok(resend_key) = env::var("RESEND_API_KEY") {
        let key = resend_key.trim();
        if !key.is_empty() {
            let endpoint = env::var("RESEND_API_URL")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_RESEND_URL.to_string());

            let client = reqwest::Client::new();
            let resp = client
                .post(&endpoint)
                .bearer_auth(key)
                .json(&json!({
                    "from": formatted.from,
                    "to": [formatted.to],
                    "reply_to": formatted.reply_to,
                    "subject": formatted.subject,
                    "text": formatted.text_body,
                    "html": formatted.html_body,
                }))
                .send()
                .await
                .map_err(|e| format!("Resend request failed: {e}"))?;

            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                return Err(format!("Resend returned HTTP {status}: {body}"));
            }
            println!(
                "[inquiry:resend] to=\"{}\" reply_to=\"{}\" subject=\"{}\"",
                formatted.to, formatted.reply_to, formatted.subject
            );
            return Ok(DeliveryMethod::Resend);
        }
    }

    if let Ok(postmark_token) = env::var("POSTMARK_SERVER_TOKEN") {
        let token = postmark_token.trim();
        if !token.is_empty() {
            let endpoint = env::var("POSTMARK_API_URL")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| DEFAULT_POSTMARK_URL.to_string());

            let client = reqwest::Client::new();
            let resp = client
                .post(&endpoint)
                .header("X-Postmark-Server-Token", token)
                .header("Accept", "application/json")
                .json(&json!({
                    "From": formatted.from,
                    "To": formatted.to,
                    "ReplyTo": formatted.reply_to,
                    "Subject": formatted.subject,
                    "TextBody": formatted.text_body,
                    "HtmlBody": formatted.html_body,
                }))
                .send()
                .await
                .map_err(|e| format!("Postmark request failed: {e}"))?;

            if !resp.status().is_success() {
                let status = resp.status();
                let body = resp.text().await.unwrap_or_default();
                return Err(format!("Postmark returned HTTP {status}: {body}"));
            }
            println!(
                "[inquiry:postmark] to=\"{}\" reply_to=\"{}\" subject=\"{}\"",
                formatted.to, formatted.reply_to, formatted.subject
            );
            return Ok(DeliveryMethod::Postmark);
        }
    }

    println!(
        "[inquiry:logged] to=\"{}\" reply_to=\"{}\" subject=\"{}\" len={}",
        formatted.to,
        formatted.reply_to,
        formatted.subject,
        message.len()
    );
    Ok(DeliveryMethod::Logged)
}
