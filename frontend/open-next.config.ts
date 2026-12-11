// OpenNext adapter for Cloudflare Workers. No incremental cache on purpose: pages are
// authenticated financial data and are never shared between users.
import { defineCloudflareConfig } from "@opennextjs/cloudflare";

export default defineCloudflareConfig({});
