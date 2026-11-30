import {
  AUTHOR_NAME,
  OG_IMAGE,
  OPERATING_SYSTEMS,
  RELEASES_URL,
  REPO_URL,
  SITE_DESCRIPTION,
  SITE_NAME,
  SITE_URL,
} from "@/lib/site";

// schema.org description of the app for search engines and AI assistants.
const SOFTWARE_APPLICATION = {
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: SITE_NAME,
  description: SITE_DESCRIPTION,
  url: SITE_URL,
  image: new URL(OG_IMAGE.url, SITE_URL).href,
  applicationCategory: "MultimediaApplication",
  operatingSystem: OPERATING_SYSTEMS.join(", "),
  downloadUrl: RELEASES_URL,
  codeRepository: REPO_URL,
  isAccessibleForFree: true,
  offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
  author: { "@type": "Person", name: AUTHOR_NAME },
};

/**
 * The JSON-LD payload for a `<script type="application/ld+json">`, with `<` escaped
 * so it can never close the tag (see the Next.js JSON-LD guide).
 */
export const SOFTWARE_APPLICATION_JSON_LD = JSON.stringify(SOFTWARE_APPLICATION).replace(
  /</g,
  "\\u003c",
);
