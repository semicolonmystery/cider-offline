import { readFileSync } from "node:fs";
import { join } from "node:path";

import { DOCS_URL } from "@/lib/site";

// The book's table of contents. `next build` runs with web/ as the working directory.
const SUMMARY_PATH = join(process.cwd(), "..", "docs", "src", "SUMMARY.md");

// A chapter link in SUMMARY.md: `[Title](path/to/chapter.md)`. Draft chapters
// (`[Title]()`) and external links don't match.
const CHAPTER_LINK = /\[([^\]]*)\]\(\s*<?([^)\s>]+\.md)>?\s*\)/g;

export interface DocsChapter {
  title: string;
  url: string;
}

/** Every chapter page mdBook renders, in SUMMARY.md order, with its title and absolute URL. */
export function docsChapters(): DocsChapter[] {
  const summary = readFileSync(SUMMARY_PATH, "utf8");
  const chapters = new Map<string, string>();
  for (const [, title, path] of summary.matchAll(CHAPTER_LINK)) {
    const page = path.replace(/^\.\//, "").replace(/\.md$/, ".html");
    const url = new URL(page, DOCS_URL).href;
    if (!chapters.has(url)) chapters.set(url, title);
  }
  return Array.from(chapters, ([url, title]) => ({ title, url }));
}

/** Absolute URLs of every chapter page mdBook renders, in SUMMARY.md order. */
export function docsChapterUrls(): string[] {
  return docsChapters().map(({ url }) => url);
}
