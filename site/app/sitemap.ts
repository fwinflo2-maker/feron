import type { MetadataRoute } from "next";
import { ADRESSE, DOCS } from "@/lib/site";
import { LECONS } from "@/lib/visite";

export default function sitemap(): MetadataRoute.Sitemap {
  return ["/", "/atlas", "/telecharger", "/decouvrir", "/technologie", "/construire", "/pourquoi", "/console", "/exemples", "/atelier", ...DOCS.map((d) => d.href), ...LECONS.map((l) => `/visite/${l.id}`)].map((chemin) => ({ url: ADRESSE + chemin }));
}
