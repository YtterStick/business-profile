const DEFAULT_TO_EMAIL = "inquiries@miterlinesystems.com";
const DEFAULT_FROM_EMAIL = "Miterline Systems <inquiries@miterlinesystems.com>";

function escapeHtml(input) {
  return String(input || "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#x27;");
}

function jsonResponse(payload, status = 200) {
  return new Response(JSON.stringify(payload), {
    status,
    headers: {
      "Content-Type": "application/json; charset=utf-8",
      "Cache-Control": "no-store",
    },
  });
}

function buildEmail(name, email, track, message) {
  const subject = `[Inquiry · ${track}] ${name}`;
  const text = [
    "New project brief received via Miterline Systems",
    "",
    `Name: ${name}`,
    `Work Email: ${email}`,
    `Engagement Track: ${track}`,
    "",
    "Project Brief:",
    message,
    "",
    "---",
    `Reply directly to this email to respond to ${email}.`,
  ].join("\n");

  const html = `<!DOCTYPE html>
<html lang="en">
<body style="margin:0;padding:24px;background:#F4F6F9;color:#0F172A;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',sans-serif;line-height:1.55;">
  <table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:600px;margin:0 auto;background:#FFFFFF;border:1px solid #CBD5E1;">
    <tr>
      <td style="padding:20px 24px;background:#0B1B34;color:#FFFFFF;">
        <div style="font-size:11px;letter-spacing:0.12em;text-transform:uppercase;color:#93C5FD;font-family:monospace;">DIRECT INQUIRY</div>
        <div style="font-size:20px;font-weight:700;margin-top:6px;">${escapeHtml(track)}</div>
      </td>
    </tr>
    <tr>
      <td style="padding:24px;">
        <table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="border-collapse:collapse;font-size:14px;">
          <tr>
            <td style="padding:8px 0;color:#475569;width:140px;border-bottom:1px solid #E2E8F0;"><strong>Name</strong></td>
            <td style="padding:8px 0;color:#0F172A;border-bottom:1px solid #E2E8F0;">${escapeHtml(name)}</td>
          </tr>
          <tr>
            <td style="padding:8px 0;color:#475569;border-bottom:1px solid #E2E8F0;"><strong>Work Email</strong></td>
            <td style="padding:8px 0;color:#0F172A;border-bottom:1px solid #E2E8F0;">${escapeHtml(email)}</td>
          </tr>
          <tr>
            <td style="padding:8px 0;color:#475569;border-bottom:1px solid #E2E8F0;"><strong>Engagement Track</strong></td>
            <td style="padding:8px 0;color:#0F172A;border-bottom:1px solid #E2E8F0;">${escapeHtml(track)}</td>
          </tr>
        </table>
        <div style="margin-top:20px;">
          <div style="font-size:11px;letter-spacing:0.12em;text-transform:uppercase;color:#475569;font-family:monospace;margin-bottom:8px;">PROJECT BRIEF</div>
          <div style="padding:14px 16px;background:#F4F6F9;border:1px solid #E2E8F0;border-left:3px solid #1D4ED8;font-size:14px;color:#0F172A;white-space:pre-wrap;">${escapeHtml(message)}</div>
        </div>
        <p style="margin:20px 0 0;font-size:12px;color:#64748B;">Reply directly to this email to reach ${escapeHtml(email)}.</p>
      </td>
    </tr>
  </table>
</body>
</html>`;

  return { subject, text, html };
}

export async function onRequestPost(context) {
  let payload;
  try {
    payload = await context.request.json();
  } catch {
    return jsonResponse({ status: "error", error: "Invalid JSON request body." }, 400);
  }

  const name = String(payload?.name || "").trim();
  const email = String(payload?.email || "").trim();
  const track = String(payload?.track || "").trim() || "Custom Multi-Tenant SaaS";
  const message = String(payload?.message || "").trim();

  if (!name || !email || !message) {
    return jsonResponse(
      { status: "error", error: "Name, work email, and project brief are required." },
      400
    );
  }

  if (!email.includes("@") || !email.includes(".")) {
    return jsonResponse(
      { status: "error", error: "Please enter a valid work email address." },
      400
    );
  }

  const env = context.env || {};
  const to = (env.INQUIRY_TO_EMAIL || DEFAULT_TO_EMAIL).trim();
  const from = (env.INQUIRY_FROM_EMAIL || DEFAULT_FROM_EMAIL).trim();
  const { subject, text, html } = buildEmail(name, email, track, message);

  if (env.RESEND_API_KEY && env.RESEND_API_KEY.trim()) {
    const resp = await fetch(env.RESEND_API_URL || "https://api.resend.com/emails", {
      method: "POST",
      headers: {
        Authorization: `Bearer ${env.RESEND_API_KEY.trim()}`,
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        from,
        to: [to],
        reply_to: email,
        subject,
        text,
        html,
      }),
    });

    if (!resp.ok) {
      const errText = await resp.text().catch(() => "");
      console.error("[inquiry:resend:error]", resp.status, errText);
      return jsonResponse(
        {
          status: "error",
          error: "Could not deliver inquiry right now. Please copy the direct email above.",
        },
        502
      );
    }

    return jsonResponse({ status: "received", track, reply_to: email, delivery: "resend" }, 201);
  }

  if (env.POSTMARK_SERVER_TOKEN && env.POSTMARK_SERVER_TOKEN.trim()) {
    const resp = await fetch(env.POSTMARK_API_URL || "https://api.postmarkapp.com/email", {
      method: "POST",
      headers: {
        "X-Postmark-Server-Token": env.POSTMARK_SERVER_TOKEN.trim(),
        Accept: "application/json",
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        From: from,
        To: to,
        ReplyTo: email,
        Subject: subject,
        TextBody: text,
        HtmlBody: html,
      }),
    });

    if (!resp.ok) {
      const errText = await resp.text().catch(() => "");
      console.error("[inquiry:postmark:error]", resp.status, errText);
      return jsonResponse(
        {
          status: "error",
          error: "Could not deliver inquiry right now. Please copy the direct email above.",
        },
        502
      );
    }

    return jsonResponse({ status: "received", track, reply_to: email, delivery: "postmark" }, 201);
  }

  console.log(
    JSON.stringify({
      event: "inquiry_logged",
      to,
      reply_to: email,
      subject,
      track,
      len: message.length,
    })
  );
  return jsonResponse({ status: "received", track, reply_to: email, delivery: "logged" }, 201);
}

export async function onRequestOptions() {
  return new Response(null, { status: 204 });
}
