import type { NextConfig } from "next";
import { initOpenNextCloudflareForDev } from "@opennextjs/cloudflare";

// The Rust API. The browser only talks to this app; /api/* is proxied, so the session cookie
// stays first-party and the API needs no CORS. Rewrites are resolved at build time, so
// API_URL must be set when building for Cloudflare Workers.
const apiURL = process.env.API_URL ?? "http://localhost:8092";

const nextConfig: NextConfig = {
  async rewrites() {
    return [{ source: "/api/:path*", destination: `${apiURL}/api/:path*` }];
  },
};

export default nextConfig;

// Gives `next dev` access to Cloudflare bindings (env, KV, …) through getCloudflareContext().
initOpenNextCloudflareForDev();
