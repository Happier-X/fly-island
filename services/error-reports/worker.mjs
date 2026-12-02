import { DurableObject } from "cloudflare:workers";

const stages = new Set(["host_module", "host_window", "app_view", "message_loop", "panic"]);
const repository = "Happier-X/fly-island";

export default {
  async fetch(request, env) {
    if (new URL(request.url).pathname !== "/report") {
      return new Response(null, { status: 404 });
    }
    if (request.method !== "POST") {
      return new Response(null, { status: 405, headers: { Allow: "POST" } });
    }

    const length = Number(request.headers.get("Content-Length"));
    if (!Number.isInteger(length) || length < 1 || length > 512) {
      return new Response(null, { status: 413 });
    }
    if (!(await env.CLIENT_LIMIT.limit({ key: request.headers.get("CF-Connecting-IP") })).success) {
      return new Response(null, { status: 429 });
    }

    let report;
    try {
      report = await request.json();
    } catch {
      return new Response(null, { status: 400 });
    }
    if (!report || Object.keys(report).length !== 3 ||
        typeof report.version !== "string" || !/^\d{1,4}\.\d{1,4}\.\d{1,4}$/.test(report.version) ||
        !stages.has(report.stage) ||
        (report.code !== null && (!Number.isInteger(report.code) ||
          report.code < -2147483648 || report.code > 2147483647))) {
      return new Response(null, { status: 400 });
    }

    const key = `${report.version}:${report.stage}:${report.code}`;
    const issue = env.ISSUES.get(env.ISSUES.idFromName(key));
    return new Response(null, { status: await issue.report(report) });
  },
};

export class ErrorIssue extends DurableObject {
  pending;

  async report(report) {
    this.pending ??= this.createIssue(report);
    try {
      return await this.pending;
    } finally {
      this.pending = undefined;
    }
  }

  async createIssue({ version, stage, code }) {
    if (await this.ctx.storage.get("issue")) {
      return 204;
    }
    if (!(await this.env.WRITE_LIMIT.limit({ key: repository })).success) {
      return 429;
    }

    const errorCode = code === null ? "未提供" : `0x${(code >>> 0).toString(16).toUpperCase().padStart(8, "0")}`;
    const response = await fetch(`https://api.github.com/repos/${repository}/issues`, {
      method: "POST",
      headers: {
        "Authorization": `Bearer ${this.env.GITHUB_ISSUES_TOKEN}`,
        "Accept": "application/vnd.github+json",
        "Content-Type": "application/json",
        "User-Agent": "fly-island-error-reports",
      },
      body: JSON.stringify({
        title: `[自动错误报告] ${version} · ${stage} · ${errorCode}`,
        body: `版本：${version}\n\n出错阶段：${stage}\n\n错误码：${errorCode}`,
      }),
      signal: AbortSignal.timeout(8000),
    });
    if (response.status !== 201) {
      return 502;
    }
    const issue = await response.json();
    await this.ctx.storage.put("issue", issue.number);
    return 201;
  }
}
