# Frontend architecture (`frontend/`)

Next.js 16 (App Router, React 19, TypeScript), deployed to **Cloudflare Workers** with
[OpenNext](https://opennext.js.org/cloudflare). Read `frontend/AGENTS.md` and the docs in
`frontend/node_modules/next/dist/docs/` before using a Next.js API: this version differs from older
training data.

```
frontend/
├── proxy.ts                   # redirects "/" (and any path without a locale) to /<locale>/…
├── next.config.ts             # /api/* rewrite to the Rust API (API_URL, resolved at build time)
├── open-next.config.ts        # OpenNext adapter; no shared incremental cache on purpose
├── wrangler.jsonc             # Worker name, compatibility flags, assets
├── dictionaries/              # pt-BR.json, en.json — every user-facing string
├── lib/
│   ├── i18n.ts                # locales (pt-BR default), negotiation
│   ├── dictionaries.ts        # getDictionary(); pt-BR typed against en
│   ├── format.ts              # formatMoney(cents), formatDate(iso) — the only formatting
│   ├── api.ts                 # the only module that calls the API from the browser
│   └── session.ts             # server-only: getCurrentUser() forwards DESENROLASID to the API
└── app/[lang]/                # every route lives under the locale segment
    ├── layout.tsx             # <html lang>, static params for each locale
    ├── page.tsx               # home: links to sign-up and sign-in
    ├── _auth/                 # sign-in and sign-up forms, field, form state, signed-in redirect
    ├── sign-in/, sign-up/     # public; a signed-in person goes to the dashboard
    └── dashboard/             # private: visitors go to sign-in; sign-out button
```

- **Server Components by default**; `"use client"` only where interaction or browser APIs need it.
  Client components receive their strings as props from a server component's dictionary.
- **No hard-coded user-facing text**: every string comes from `dictionaries/`. `pt-BR.json` is typed
  against `en.json`, so a missing key fails the build.
- **Private pages** call `getCurrentUser(locale)` (`lib/session.ts`) on the server and
  `redirect` visitors to sign-in; the API is the only judge of a session.
- **API access only through `lib/api.ts`**, which calls the same-origin `/api/*` and sends
  `Accept-Language` with the page's locale, so API messages match the page.
- **Money and dates only through `lib/format.ts`**: amounts arrive as integer cents
  (`123456` → `R$ 1.234,56`), dates as `YYYY-MM-DD` (`2026-12-06` → `06/12/2026`). No calculation
  of interest or installments in the frontend.
- Mobile-first CSS Modules, from 360 px up with no horizontal scroll; no UI library until a spec
  justifies one.
- Cloudflare: `npm run dev` (Next dev server with bindings), `npm run preview` (Workers runtime
  locally), `npm run deploy`. Secrets and `API_URL` live in the Cloudflare dashboard / Workers
  Builds, never in the repository. Authenticated pages are never cached across users.
