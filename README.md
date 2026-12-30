# Rupirate E-Store

A rich-featured e-commerce platform built with **Laravel for Rust** and the
**rupirate** package facade — catalog, channels, inventory, sales
operations, marketing, customers, and a headless API in one application.

## Features

- **Catalog** — seven product types (simple, configurable with variants,
  virtual, downloadable, grouped, bundle, booking), attribute families
  with configurable attributes/options, variant combination builder,
  brands, relations (related/up-sell/cross-sell), SEO meta, sitemap.
- **Channels, locales, currencies, tax** — hostname-resolved channels with
  catalog visibility, product/category translations with RTL support,
  multi-currency display with exact decimal exchange rates, tax
  categories/rates by country/state/postcode (inclusive or exclusive).
- **Shipping & payments** — zones and methods (flat, free-over, weight
  tiers, per-item, pickup) with server-side quotes; payment registry with
  card checkout, bank transfer, cash on delivery, and custom offline
  methods.
- **Inventory** — multiple warehouses, per-source stock, priority
  reservations split across sources, movement ledger, transfers,
  adjustments, low-stock alerts (once per threshold crossing), backorder
  policies.
- **Sales operations** — numbered invoices with PDF download, partial
  shipments with tracking, partial refunds with restock, transaction
  ledger, order history/comments, RMA returns.
- **Customers** — groups with group pricing, wishlist, compare, moderated
  reviews with verified-purchase flags, address book, GDPR export/deletion,
  social login, TOTP two-factor authentication.
- **Marketing** — catalog + cart price rules (conditions/actions,
  buy-X-get-Y, free shipping), coupons, CMS pages/blocks, scheduled
  banners, newsletter with double opt-in, campaigns and open/click
  tracking, search terms/synonyms/redirects, URL rewrites.
- **Downloads** — entitlements granted on payment, delivered through a
  temporary signed proxy route that enforces per-file download limits.
- **API & webhooks** — REST API v1 for storefront and admin (framework
  personal access tokens with scopes, rate limits), signed outgoing webhooks with
  retries and a delivery log.
- **Extensions** — booking slots with capacity/blackouts/reminders,
  subscription plans with trial/discount and scheduler renewals, gift
  cards with balance ledger and scheduled delivery, loyalty points
  (earn on payment, group multipliers, capped redemption, expiry),
  and B2B company accounts (buyer/approver/admin members, approval
  workflow, quote requests, quantity tier pricing, pay-later credit
  terms with due-date reminders), and a multi-vendor marketplace
  (seller applications and storefronts, product approval, global /
  category / per-seller commissions with an earnings ledger, split
  seller orders with per-seller shipment tracking, payout requests
  with holds, sold-by filtering and seller ratings).
- **Themes & PWA** — two built-in storefront themes (Atelier, Harbor)
  with per-channel assignment, admin preview, logo/announcement/color
  customization; installable PWA with service worker (network-first
  pages, cached build assets, offline fallback).
- **MCP agent tools** — Model Context Protocol compatible JSON-RPC
  endpoint at `POST /api/mcp` (catalog search, product detail, order
  lookup, inventory check, low-stock list, sales summary) authorized
  with the same framework tokens/scopes as the REST API.
- **Admin depth** — shared datagrid (search, sort, column visibility,
  mass actions) on the main admin lists; import/export (CSV/XLSX) with validation reports,
  sales/tax/customer/coupon/low-stock reports, roles & permissions UI,
  notification center, audit-log viewer, backup/health/pulse ops page.

## Stack

- Laravel for Rust 0.7 (SQLite by default) with Inertia + React +
  TypeScript + Tailwind.
- One `rupirate` facade dependency; each package is a feature flag
  (cashier, permission, activitylog, settings, medialibrary,
  image, captcha, sitemap, feed, robots-txt, response-cache,
  suspicious-login, site-search, localization, money, pdf, socialite,
  fortify, webhook, excel, analytics, backup, health, pulse).
- Framework built-ins first (auth, validation, queues, mail,
  notifications, cache, filesystem, scheduling, search, head/meta);
  store code is domain logic only.

## Quick start

Requirements: Rust 1.99+, Node 22.18+/24.11+.

```bash
cp .env.example .env
cargo run -- key:generate        # writes APP_KEY into .env
npm ci
npm run build                    # frontend assets
cargo run -- migrate:fresh --seed --force
cargo run                        # http://localhost:8000
```

For development with hot reload (server + queue worker + Vite):

```bash
npm run dev
```

The seed is idempotent — `cargo run -- db:seed` can run repeatedly
without duplicating the demo catalog.

### Demo accounts

Seeded by `db:seed` (password `password` for all):

| Role     | Email                  |
| -------- | ---------------------- |
| Admin    | `admin@example.com`    |
| Customer | `customer@example.com` |
| Seller   | `seller@example.com`   |

The demo catalog includes simple, configurable (variants), grouped,
bundle, downloadable, virtual, booking, and gift-card products,
channels/locales/currencies, tax and shipping defaults, CMS pages and
a banner, a `WELCOME10` coupon, price rules, reviews, a subscription
plan, a demo gift card (`GIFT-DEMO-2026-0001`), loyalty points, a demo
company (`customer@example.com` buys, `approver@example.com` approves;
credit limit and approval threshold set), tier prices, a priced quote,
an approved demo seller (Demo Crafts, live products, a category
commission rate and a paid seller order in the commission ledger),
and paid demo orders. Change or remove the demo
accounts before any real deployment.

## Configuration

Copy `.env.example` to `.env`; every variable is documented there.
Highlights:

- `APP_KEY` — required; signs download links and encrypts secrets.
  Generate with `cargo run -- key:generate`.
- `DB_CONNECTION` / `DATABASE_URL` — SQLite file by default
  (`sqlite:database/database.sqlite?mode=rwc`).
- `SOCIALITE_ROUTES=false` and `WEBHOOK_RECEIVE_ROUTE_ENABLED=false` —
  keep these off; the store owns social-login routes and only sends
  webhooks. Social providers activate when their client id/secret pairs
  are set.
- Card payments are configured in **Admin → Settings** (Stripe keys are
  stored encrypted, not in `.env`).
- `BACKUP_*`, `HEALTH_*`, `PULSE_*`, `ANALYTICS_*` — ops surfaces and the
  optional GA4 traffic card.

Store-level settings (store name, currency, tax-inclusive pricing,
reservation TTLs, shipping/payment defaults) live in the admin panel.

## API & webhooks

- Storefront API: `/api/v1/products`, `/categories`, `/cart`,
  `/checkout/quote`, `/checkout/orders`, `/orders` (guest cart via
  `X-Cart-Token`, optional bearer token for customer pricing).
  `POST /api/v1/checkout/orders` places the order through the same
  checkout engine (pricing rules, stock reservation, coupons, tax,
  loyalty, gift cards, B2B approval) and returns `checkout_url` when
  Stripe payment is due; offline methods return a pending/unpaid order.
- Admin API: `/api/v1/admin/*` behind framework tokens with scopes
  (`products`, `categories`, `orders`, `customers`, `inventory`
  read/write) plus an admin-account check. Issue tokens in
  **Admin → Developers**, which also documents the API.
- MCP: `POST /api/mcp` speaks JSON-RPC 2.0 (`initialize`, `ping`,
  `tools/list`, `tools/call`). Send a framework bearer token; catalog
  tools accept any valid token, `order_lookup` is own-orders unless
  the token is an admin's with `orders:read`, and inventory/sales
  tools require an admin token with `inventory:read` / `orders:read`.
  Money is integer cents.
- Webhooks: per-endpoint HMAC-SHA256 signing, stable delivery ids,
  bounded retries with backoff, delivery log. Events:
  `order.created`, `order.paid`, `order.shipped`, `order.refunded`,
  `product.updated`, `customer.created`.

## Tests & checks

```bash
cargo test                  # feature tests
cargo clippy --all-targets
cargo fmt --check
npm run types:check
npm run build
```

## Roadmap

`ROADMAP.md` tracks the platform phases, the package map, and the
working rules (framework built-in first, rupirate package next,
hand-roll only store domain logic).
