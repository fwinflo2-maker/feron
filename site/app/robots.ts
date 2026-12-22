import type { MetadataRoute } from "next";
import { ADRESSE } from "@/lib/site";

export default function robots(): MetadataRoute.Robots {
  return { rules: { userAgent: "*", allow: "/" }, sitemap: `${ADRESSE}/sitemap.xml` };
}
