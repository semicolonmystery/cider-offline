import { docsChapters } from "@/lib/docs";
import {
  DOCS_URL,
  OPERATING_SYSTEMS,
  RELEASES_URL,
  REPO_URL,
  SITE_DESCRIPTION,
  SITE_NAME,
  SITE_PROMISE,
  SITE_URL,
} from "@/lib/site";

// /llms.txt (https://llmstxt.org): a Markdown summary of the site for AI assistants,
// rendered once at build time into the static export.
export const dynamic = "force-static";

export function GET() {
  const body = [
    `# ${SITE_NAME}`,
    "",
    `> ${SITE_DESCRIPTION}`,
    "",
    `${SITE_PROMISE} Free, for ${OPERATING_SYSTEMS.join(", ")}.`,
    "",
    "## Docs",
    "",
    `- [Overview](${DOCS_URL})`,
    ...docsChapters().map(({ title, url }) => `- [${title}](${url})`),
    "",
    "## Links",
    "",
    `- [Website](${SITE_URL})`,
    `- [Download (latest release)](${RELEASES_URL})`,
    `- [Source code](${REPO_URL})`,
    "",
  ].join("\n");

  return new Response(body, {
    headers: { "Content-Type": "text/markdown; charset=utf-8" },
  });
}
