# Rupirate E-Store — Platform Roadmap

Goal: a rich-featured e-commerce platform in **Laravel for Rust**, built on
**rupirate packages**, kept under the **Rupirate** brand — a full-scale
commerce platform (catalog, channels, inventory, sales, marketing,
customers, API), not a demo storefront.

Target feature set: seven product types (simple, configurable, virtual,
downloadable, grouped, bundle, booking), attribute families,
multi-channel/multi-locale/multi-currency, multi-source inventory,
orders/invoices/shipments/refunds/RMA, catalog and cart rules, customer
groups, wishlists, reviews, GDPR, search/SEO tooling, import, and
REST/GraphQL APIs.

## Where we are (audited 2026-12-21, main @ 10ce28b)

Done:
- Simple products, category tree (parent/position), brands, product images,
  free-form product attributes, featured/active flags, SKU, compare-at price.
- Cart (guest + user), coupons (percent/fixed, limits, dates), checkout with
  stock reservation/release, Stripe via `rupirate-cashier`, order confirmation
  mail, order status/payment status, CSV order export.
- Auth (register/login/forgot/reset), account orders/profile/password,
  addresses used at checkout, admin CRUD for products/categories/orders/
  customers/coupons/settings, bulk product actions, dashboard.
- Rupirate wired in: cashier, sanctum, permission (role fallback),
  activitylog (order updates), settings, medialibrary, image (OG),
  captcha (honeypot), sitemap, feed, robots-txt, response-cache,
  suspicious-login, site-search.
- SEO basics: robots.txt, product feed, OG images.
- Tests: checkout (7), api version, welcome. Frontend: Inertia + React + TS.

Phase 1 landed locally 2026-12-21 (uncommitted): attribute families,
catalog attributes/options, brands admin; all product types with variant
editor + combination builder, relations, grouped/bundle components,
downloadable files and entitlements; grouped/bundle/virtual/downloadable
purchase flows; product SEO meta via framework head support; sitemap
populated with active product/category URLs through the sitemap package.
23 tests green, clippy clean, frontend typecheck/build pass.

Phase 2a landed locally 2026-12-21 (uncommitted): channels (hostname
resolution, catalog visibility pivots), locales with product/category
translations and storefront switcher (rupirate-localization for locale
parsing/direction/negotiation), currencies with exact decimal exchange
rates and converted display prices (rupirate-money; base-currency cents
stay the source of truth, orders snapshot display currency/rate/totals),
tax categories/rates by country/state/postcode with tax-inclusive setting.
28 tests green, clippy clean, frontend typecheck/build pass.

Phase 2b landed locally 2026-12-21 (uncommitted), completing Phase 2:
shipping zones (country/state/postcode-range regions) and methods
(flat, free-over-minimum, weight tiers, per-item, pickup) with
server-side quotes, checkout selection and order snapshots; seeded
standard/free methods preserve the old flat + free-over behaviour.
Payment-method registry (card via cashier, bank transfer, cash on
delivery, custom offline methods; Paddle row registered but hidden —
cashier's Paddle checkout needs pre-created catalog prices, so it
cannot charge arbitrary cart totals yet). Offline orders start
pending/unpaid; downloads unlock when payment is marked paid.
34 tests green, clippy clean, frontend typecheck/build pass. The store
now depends on the `rupirate` facade crate (one feature per package,
including `image_og` and `captcha_honeypot` sub-features) instead of
individual `rupirate-*` dependencies.

Phase 3a landed locally 2026-12-21 (uncommitted): inventory sources
(warehouses with priority, country/address, optional channel assignment),
per-source stock for products and variants, reservations split across
sources by priority at checkout, release on cancel/payment failure/expiry
(48h TTL, hourly scheduler), deduction on payment, stock-movement ledger
(reserve/release/deduct/adjust/transfer), admin stock grid with per-source
quantity editing, adjustments with reason, transfers, low-stock threshold
per product with admin list + queued notification to admins, and per-product
backorder policy (deny/allow/notify) respected in cart/checkout/storefront.
Stock source of truth is `inventory_items` (on-hand + reserved per source);
`products.stock` / `product_variants.stock` mirror total available
(quantity − reserved) and are recomputed after every inventory mutation.
Existing stock migrated into a seeded default source; pools created before
this phase materialize lazily from their `stock` value. Backorders reserve
past zero on the default source, so available goes negative by the owed
quantity. No rupirate package owns warehouse stock (facade feature list
checked); alerts use framework notifications, expiry the framework
scheduler.

Phase 3b landed locally 2026-12-21 (uncommitted), completing Phase 3:
sales operations in the admin order workspace and customer account —
numbered invoices (INV sequence) generated on payment or created by
admin for offline orders, with line/tax/shipping snapshots, printable
HTML view, PDF download through the facade `pdf_printpdf` feature
(printpdf engine, no Chrome binary at runtime) and customer email;
partial/full shipments with carrier/tracking, pending → shipped →
delivered flow and derived order status (partially_shipped / shipped /
completed); partial/full refunds per item with shipping/tax
adjustments, optional restock into a chosen source, and
partially_refunded/refunded payment status; a payment-transaction
ledger (payment/capture/refund rows with gateway ids); order history
timeline with admin comments and a customer-visibility flag; and RMA
returns (customer request → approve/reject → receive/restock →
refund/close) with emails at each step. Stock reconciliation: payment
deducts all reservations, shipment deducts only the shipped fraction
of still-reserved units, so cash-on-delivery orders shipped before
payment and shipments created after payment both deduct each unit
exactly once. Reservation TTL is configurable in Settings
(`reservation_ttl_hours`, default 48; `offline_reservation_ttl_hours`,
default 168 for bank transfer / cash on delivery). Checked and not
adopted: facade `comments` (threaded/moderated; history needs status
snapshots + visibility) and `model_states` (order status is derived
from quantities, not a fixed transition graph); admin audit entries
use activitylog, customer email uses framework mail. Cashier has no
refund API yet, so card refunds are recorded as `manual_required`
for completion in the gateway dashboard. 41 tests green, clippy
clean, frontend typecheck/build pass.

Missing / partial (platform gaps):
- Product types beyond simple; variants; attribute definitions, options and
  families (EAV-style); product relations (related/up-sell/cross-sell).
- Channels, locales/translations, currencies + exchange rates.
- Inventory sources/warehouses, per-source stock, reservations, movements,
  low-stock alerts, backorders.
- Tax categories/rates/zones; shipping zones/methods/carriers; payment
  methods beyond Stripe (COD, bank transfer, PayPal, wallets).
- Sales operations: invoices, shipments/tracking, refunds, transactions,
  order history/comments, RMA/returns, EU withdrawal.
- Customers: groups + group pricing, wishlist, compare, reviews/ratings,
  address book CRUD, GDPR export/delete, social login, 2FA/passkeys.
- Marketing: catalog price rules, cart rules engine, newsletter/campaigns,
  CMS pages/blocks, banners, search terms/synonyms/redirects, URL rewrites.
- Admin: roles/permissions UI, reports/analytics, import/export
  (products/customers/tax), notifications, audit log UI, data-grid filters.
- API: REST storefront/admin API (sanctum tokens), webhooks, GraphQL later.
- Ops: backup, health, pulse/queues UI, response-cache controls, themes/PWA.

## Rupirate package map (use ours first, no duplication)

| Need | Rupirate package |
| --- | --- |
| Payments/subscriptions | cashier |
| API tokens | framework built-in (`auth.tokens()`, scopes) — sanctum deprecated 2026-12-29 |
| OAuth2 server (later) | passport |
| Social login | socialite |
| 2FA / auth flows | framework 2FA + fortify gate (0.4), passkeys |
| Roles/permissions | permission |
| Audit trail | activitylog |
| Settings | settings |
| Media/images | medialibrary, image |
| Import/export spreadsheets | excel |
| Invoice PDFs | pdf |
| Email campaigns/newsletter | newsletter, mailcoach-sdk |
| Localization/translations | localization |
| Slugs/tags/comments | sluggable, tags, comments |
| Nested category tree | nested-sets (evaluate vs current parent_id) |
| Order/product states | model-states |
| Sorting | sortable |
| Search | site-search |
| SEO | sitemap, feed, robots-txt |
| Cache | response-cache |
| Security | captcha, suspicious-login, csp |
| Webhooks in/out | webhook |
| Reports | analytics |
| Backup/health/queues | backup, health, pulse |
| Money | money (check ISO 4217 completeness first) |
| AI/agent surface | mcp |

Rule (Saad, 2026-12-18): one package per purpose, merged, one clean API —
do not rebuild in the store what a rupirate package already owns; if a
package is missing a commerce need, extend the package or record the gap.

## Phases

Each phase lands with migrations, admin + storefront UI where relevant,
feature tests, `cargo test`, `cargo clippy --all-targets`, `npm run
types:check`, and `npm run build` green. No phase is "done" on a report
alone.

### Phase 1 — Catalog foundation
- Product types: simple, configurable (variants), virtual, downloadable,
  grouped, bundle. Booking deferred to Phase 6.
- Attribute definitions + options + attribute families; variant generation
  from configurable attributes; per-variant SKU/price/stock/image.
- Cart/checkout/order items carry variant identity and snapshot name/SKU.
- Product relations: related, up-sell, cross-sell.
- Populate `/sitemap.xml` with product/category URLs; product SEO fields
  (meta title/description/keywords).
- Admin: attributes, families, brands CRUD; variant editor in product form.
Acceptance: a configurable product can be created in admin, bought in a
chosen variant, and the order shows that variant; grouped/bundle pricing
and downloadable delivery records exist; tests cover each type.

### Phase 2 — Channels, locales, currencies, tax, shipping
- Channels (domain/code, root category, theme, default locale/currency),
  locales + product/category translations (`rupirate-localization`),
  currencies + exchange rates, channel-scoped catalog visibility/pricing.
- Tax categories, rates, zones; tax-inclusive/exclusive pricing; order tax
  lines.
- Shipping zones + methods (flat, free-over, weight/table rate, pickup);
  payment methods registry: Stripe, COD, bank transfer (PayPal next).
Acceptance: same catalog sells in two channels with different currency,
language, tax and shipping outcomes, proven by checkout tests.

### Phase 3 — Inventory & sales operations
- Inventory sources/warehouses, per-source stock, reservations, stock
  movements ledger, low-stock alerts, backorder policy.
- Invoices (PDF via `rupirate-pdf`), shipments + tracking, refunds,
  transactions, order history/comments, RMA/returns workflow.
- Admin order workspace: invoice/ship/refund/return actions with
  activity-log entries.
Acceptance: an order can be invoiced, partially shipped, partially
refunded and returned, with stock and money reconciling in tests.

### Phase 4 — Customers & marketing
- Customer groups + group pricing, wishlist, compare, reviews/ratings with
  moderation, address book CRUD, GDPR export/delete, social login
  (`rupirate-socialite`), 2FA/passkeys (`rupirate-fortify`/`passkeys`).
- Catalog price rules + cart rules engine (conditions/actions), coupons on
  top of rules, newsletter subscribers + campaigns (`rupirate-newsletter`),
  CMS pages/blocks + banners, search terms/synonyms, URL rewrites.
Acceptance: a group-priced, rule-discounted product shows the right price
to the right customer; wishlist/review/CMS flows work end to end.

**Phase 4a landed (customers):** customer groups with per-product percent
off (basis points) or fixed-price rules, admin CRUD + customer assignment,
guest/unassigned = default group, applied on listing/product/variants/
cart/checkout with order group code + original unit price snapshots;
account wishlist (add/remove/move to cart, variant-aware); compare list
for guests (session) and accounts with an attribute comparison page;
product reviews with rating, verified-purchase flag from paid/completed
orders, pending moderation (admin approve/reject/delete), approved-only
average rating on listing/category/home/product/compare, one helpful
vote per session/account; address book CRUD with default shipping/billing
and checkout address selection (ownership checked); GDPR JSON data export
(profile/orders/addresses/reviews/wishlist, no secrets), account deletion
request with admin approval anonymizing profile + order contact details
while keeping order totals, cookie consent banner + privacy-page settings
recorded per account/session.

Social login and 2FA: framework built-in social login (Google/GitHub/
Microsoft OAuth, state/PKCE, verified-email handling) extended by facade
`socialite` (adds Facebook; package profile routes disabled via
`SOCIALITE_ROUTES=false`, the store owns redirect/callback and logs the
customer in; providers stay hidden and 404 until client id/secret env
vars are set; unverified provider emails never create or link accounts).
Facade `fortify` provides the password-login attempt, TOTP two-factor
(encrypted secret, confirm-before-activate, replay refusal, hashed
single-use recovery codes) and password confirmation for enrollment/
disable/regenerate; registration stays on the existing framework flow.
Checked and deferred: facade `passkeys` needs an app-owned credential
table + user-handle column, a browser WebAuthn ceremony, and deployment
RP-ID/origin config, so it is not a clean drop-in yet. Checked and
rejected: facade `comments` for reviews (no rating/verified-purchase/
aggregation; would split review data across two tables) and facade
`tags` (no Phase 4a need). Limits: no live provider round-trip tested
(fake-provider tests only), no QR image for TOTP setup (otpauth URI shown
for manual entry), billing default is stored but checkout has no separate
billing-address step, UI not browser-tested.

**Phase 4b landed (marketing), completing Phase 4:** catalog + cart price
rules in one engine (conditions: category, product, customer group, cart
subtotal/quantity, start/end dates; actions: percent/fixed off item or
cart, free shipping, buy-X-get-Y with optional free product; priority
order with stop-processing), admin CRUD under Marketing, applied in
listing/product/cart/checkout pricing. Stacking order is fixed: group
price -> catalog rules on the unit price -> cart rules (discount/free
shipping) -> coupon on the remaining subtotal; existing coupons keep
working on that basis. Orders snapshot `rule_discount_cents` plus one
`order_rule_applications` row per applied rule (name/kind/action/discount/
free-shipping); the Stripe coupon amount includes the cart-rule discount
(catalog discounts are already in the unit prices). CMS pages (slug,
title, lead, body, SEO meta, optional channel/locale with
specific-beats-generic selection, footer flag/position) render at
`/pages/{slug}` and override the built-in about/contact/shipping-returns
copy; static blocks and scheduled banners render on the homepage; footer
links come from footer-flagged pages. Newsletter: double opt-in
subscribe/confirm/unsubscribe with separate tokens, subscriber admin,
campaigns composed in admin and sent through the framework queue (one
fan-out job, one delivery job per subscriber, idempotent deliveries),
scheduled campaigns dispatched hourly by the framework scheduler, and
per-delivery open-pixel/click tracking counted once. Search: every
storefront search is logged (count, zero-result count, last results),
admin synonyms expand the query as alternatives through the existing
facade `site_search` index, synonym redirects jump straight to their
target, popular searches are suggested on the shop page and after a
zero-result search, and the admin search page lists terms with
zero-result flags. URL rewrites: admin 301/302 redirects plus automatic
301 history when a product, category, or CMS page slug changes; rewrites
are only consulted when the request would otherwise 404, so they never
shadow a live page, and hits are counted.

Built-ins/packages: framework mail + queue + scheduler + head/meta carry
the newsletter and CMS SEO; facade `site_search` remains the search
index. Checked and rejected: facade `newsletter` and `mailcoach_sdk`
(they manage list membership at an external provider, which owns
confirmation, campaign sending, and suppression — they cannot run the
in-store subscriber admin, campaign composer, queue sending, and
tracking this phase needs without provider keys; an optional provider
sync can be added later), facade `sluggable` (it generates a unique slug
on save, but CMS slugs here are merchant-controlled, shared across
channel/locale variants, and need redirect history on change — a small
store-owned slugify plus explicit validation fits), and facade `tags`
(no Phase 4b need; synonyms are not tags). Limits: tax was computed on line totals before cart-rule/coupon
discounts at this phase (fixed in the hardening pass below);
catalog rules with `min_quantity` above 1 apply in cart/checkout, not in
listing display prices; campaign click tracking covers the tracked
store link in the email, not arbitrary links inside the body; UI is
typechecked and built but not browser-tested.

### Phase 5 — API, import/export, reports, admin depth
- REST API v1 (storefront + admin) with sanctum tokens, rate limits,
  webhooks (`rupirate-webhook`) for order/product/customer events.
- Import/export products/customers/tax rates via `rupirate-excel` with
  validation reports; reports: sales, products, customers, tax, coupons,
  low stock (`rupirate-analytics` for GA4 where configured).
- Roles/permissions UI on `rupirate-permission`, admin notifications,
  audit-log viewer, backup/health/pulse surfaces.
Acceptance: headless client can browse, cart and checkout via API; a
product import round-trips; reports match seeded order totals.

**Phase 5a landed (REST API + webhooks):** `/api/v1` storefront API —
products (search via facade `site_search` + synonyms, category/brand/
type/featured filters, sort, pagination, detail with variants),
categories, cart (guest `X-Cart-Token` shown once at creation, or the
bearer customer's cart; grouped components, stock caps, repricing on
read), checkout quote (group → catalog rules → cart rules → coupon,
shipping quotes, destination tax, payment methods; places no order),
own orders. Optional bearer token prices for that customer (group +
catalog rules); an invalid token is a 401, never a guest downgrade.
Admin API behind sanctum abilities (`products/categories/orders/
customers/inventory` read+write) plus an admin-account check, so
abilities on a non-admin grant nothing: product/category CRUD (slug
uniqueness, parent-cycle guard, slug redirects, stock through
inventory), order list/detail/status (paid/cancel keep the stock
invariants; shipped/completed stay shipment-derived), customers
(safe fields only), inventory read + adjust through the movement
ledger. Consistent `{data}` / `{data, meta}` success shape, handler
errors as `{error:{code,message}}`, framework 422 validation shape,
framework `Throttle` buckets (storefront 120/min, authenticated
300/min). Admin Developers section: API token issue/revoke (plaintext
flashed once, optional expiry), webhook endpoints CRUD + test ping +
delivery log, API reference page. Webhooks use the facade `webhook`
feature (new facade feature only): per-endpoint HMAC-SHA256 signing,
stable delivery id, bounded retries with backoff, SSRF destination
policy, queued delivery job, durable delivery rows; events
`order.created/paid/shipped/refunded`, `product.updated` (admin form,
bulk, API), `customer.created` (register + social), each once per
transition. Built-ins/packages used: framework Throttle/validation/
queue/`str::random`, facade `sanctum`, `webhook`, `site_search`;
checked: the webhook package's in-memory delivery log (kept only as
the sender's internal log — the store keeps durable rows for admin
history) and its receiver route (store only sends; receiver route
documented off in `.env.example`, fails closed if enabled without a
secret). Limits: checkout quote only — no API order placement yet;
API product writes cover core fields + stock, not variants/
relations/translations (admin panel owns those); delivery log records
the final attempt summary, not one row per attempt; guest cart tokens
are stored like session ids and shown once; UI typechecked and built
but not browser-tested. 65/65 tests (8 new), clippy clean.

**Phase 5b landed (import/export, reports, admin depth, ops) — Phase 5
complete:** Import/export via facade `excel` (new facade feature):
products/customers/orders/tax-rates export CSV + XLSX, product template
download, product import CSV/XLSX matching by slug then SKU with a
per-row validation report (created/updated/skipped/errors), dry-run
mode, stock through inventory, queued job for files over 500 rows or
512 KB (upload kept on the private disk until the run finishes).
Reports are store-domain queries with date-range + channel filters and
CSV export per report: sales by day/product/category/channel, tax by
rate, shipping by method, refunds, new/top customers, abandoned carts
(items held, untouched 24h+), low stock, search terms, coupon usage;
dashboard revenue-by-day bar chart (CSS bars, the existing admin
approach — no chart library) plus unread-notification count. Facade
`analytics` checked: it reports GA4 traffic only and cannot answer
sales/tax/refund questions, so it is used only as an optional traffic
card on the reports page when a property is configured — store reports
never depend on it. Roles/permissions UI on facade `permission`:
roles CRUD, permission assignment, user assignment, built-in `admin`
role protected, last-admin lockout guard; enforcement beyond
`ensure_admin` across key sections (`catalog/orders/customers/
marketing/inventory/reports/import_export/roles/audit/ops/settings`
permissions; full admins always pass; customer role-change stays
full-admin only). Admin notification center (per-admin rows, personal
read state, dedupe keys) fed by new-order, low-stock (once per pool
per day), return-request, import and backup events. Audit-log viewer
on facade `activitylog` with log/event/subject/causer filters and
pagination (free-text narrows the fetched page — the package query has
no description search); import/export/role/backup actions now log.
Ops page: facade `backup` run (full or database-only) / list /
download / delete (only service-listed archives, plain-basename
check) with off/daily/weekly schedule setting honoured by a 02:00
scheduler tick plus weekly `backup:clean`; facade `health` detailed
report behind `ops.manage` (database/cache/queue checks; public
`/health` endpoint stays statuses-only, `health:check` every five
minutes, `health:prune` daily); facade `pulse` summary + queue depths
behind `ops.manage` with `record_pulse` on the web group and
`pulse:prune` daily (package token dashboard stays off). Also fixed:
signed-in surfaces (`/admin`, `/account`, `/checkout`, `/cart`, auth)
are excluded from the shared response cache via the package's
`DoNotCache` marker — the cache key is method + URL, so a cached admin
page could otherwise be served to another visitor. Built-ins used:
framework queue/storage/scheduler/validation/downloads; facade
features added: `excel`, `analytics`, `backup`, `health`, `pulse`
(single facade dependency kept). Limits: import covers core product
fields + stock, not variants/relations/translations; reports load
orders in memory (fine at current scale, aggregate in SQL when order
volume grows); backup destinations are local disk only (package
limit) and the archive copies the `DATABASE_URL` SQLite file, so that
path must point at the real database file; pulse buffered entries can
be lost on process exit (operational signal, not an audit log); UI
typechecked and built but not browser-tested. 73/73 tests (8 new),
clippy clean.

### Hardening pass (2026-12-21, after Phase 5)

Done: download limits enforced through a signed proxy endpoint
(temporary signed URL per entitlement, atomic use-claim, over-limit
refused; the stored file URL is no longer shown on the account page);
tax computed after cart-rule/coupon discount allocation (proportional
per line, largest-remainder, exact totals) in cart estimate, checkout,
order snapshots and the API quote; low-stock alerts once per threshold
crossing (state table, re-arms after recovery) covering every stock
mutation path. Rich idempotent demo seed (admin/customer accounts,
catalog of every product type, channels/locales/currencies, tax,
shipping, CMS, coupons/rules, reviews, one paid demo order) verified
on fresh SQLite with a second seed run producing identical counts.
README rewritten as the Rupirate E-Store product README; `.env.example`
completed. Visual pass with headless Chromium screenshots (desktop
1440px and narrow 390px: home, shop, variant product, cart, checkout,
admin dashboard/products/order workspace; saved under `screenshots/`,
gitignored) found and fixed: response-cache middleware order (appended
after Inertia it stored empty bodies and served blank pages on hits —
now outermost, with a regression test); guest pricing falling into the
wholesale group because the seed had no default group (seed now creates
the General default group and the Rupirate store name); admin nav
filling the whole narrow viewport (now behind a Menu toggle below lg);
admin product list showing "Out of stock" for virtual/downloadable/
grouped/bundle/configurable products (now a dash — stock lives on
variants/components). Product images in the seed are external URLs and
did not load in the sandbox browser (egress proxy), so screenshots show
alt text on the placeholder surface; layout was still verifiable.

### Phase 6 — Extensions & polish
- Booking products, subscriptions (cashier), gift cards, loyalty/rewards,
  B2B (quotes, company accounts) and multi-vendor marketplace as separate
  modules — these ship as opt-in extensions, not core.
- Themes, PWA, image search/AI content assists, `rupirate-mcp` agent tools
  for store operations.
Acceptance: each extension is opt-in, documented, and removable without
touching core checkout.

Phase 6a landed 2026-12-21 (booking, subscriptions, gift cards):
booking products get weekly schedule templates (weekday window, slot
duration, per-slot capacity) and blackout dates in admin; the product
page shows the next 14 days of slots with remaining seats; checkout
re-checks capacity and reserves seats (a full slot rolls the order
back), payment confirms, cancellation/account-cancel releases, and a
daily scheduler tick emails tomorrow's bookings once. Subscriptions:
plans on any product (interval, trial days, discount) shown as
purchase options; checkout requires sign-in, trial lines are free and
the subscription snapshots the discounted renewal price; account
pause/resume/skip/cancel; an hourly scheduler tick creates renewal
orders + invoices (stock reserved for physical products), honours
skip, and dunning-emails card subscriptions. Gift cards: a gift-card
product type (amount, recipient, message, scheduled delivery), codes
issued on payment (idempotent per order item), balance ledger
(issue/redeem/refund/adjust/void), partial/full redemption at checkout
with an atomic conditional debit, balance restored on cancellation,
expiry, account balance check, admin issue/adjust/void, hourly
scheduled-delivery tick. New `extensions.manage` admin permission.
Demo seed adds a bookable workshop (Mon-Fri schedules + blackout), a
gift-card product, demo card `GIFT-DEMO-2026-0001` (50.00), and a
monthly plan with 14-day trial on the notebook set; seed re-verified
idempotent on fresh SQLite. Packages checked: facade `cashier`
subscriptions need a pre-created provider price id plus a saved
payment method/provider customer — this store's hosted checkout saves
neither and offline methods must keep working, so subscriptions are
store-managed recurring orders with the payment-method code as the
payment-on-file abstraction; card renewals cannot be charged
off-session yet and go past-due with dunning instead of silently
succeeding (close by adding saved payment methods + ad-hoc recurring
prices to cashier). Facade `codes` is QR/barcodes, not redeemable-code
generation, so gift codes use framework `str::random`. Built-ins:
scheduler, mail, validation. Limits: booking capacity is re-checked
at checkout with rollback (not a database-level lock, so two truly
simultaneous checkouts for the last seat rely on that re-check);
subscription renewals do not apply tax/shipping or current catalog
price changes (snapshot price); gift-card purchase details snapshot
as JSON on the order item; UI typechecked/built, not browser-tested.
86/86 tests (8 new in tests/extensions.rs), clippy/fmt clean,
frontend types + build pass. Remaining Phase 6: loyalty/rewards,
B2B, marketplace, themes/PWA, image search/AI assists, agent tools.

Phase 6b landed 2026-12-21 (loyalty/rewards + B2B): loyalty points
earn on paid orders (configurable rate, per-customer-group earn
multiplier), ledger with earn lots + expiry (7-day warning email,
daily lapse tick), redemption at checkout with minimum + percent cap,
account history page, admin settings/adjust/multipliers, refund and
cancellation reverse earn and restore redeemed points (proportional
on partial refunds). Fixed stacking order, documented in code and
admin: group price -> tier price -> catalog rules -> cart rules ->
coupon -> loyalty points -> gift card. B2B: company accounts
(profile, tax id, credit limit, net payment terms, approval
threshold, optional pricing group) with buyer/approver/admin members;
buyer orders over the threshold wait as `pending_approval` (payment
blocked, approvers emailed, self-approval refused, rejection cancels
and restores points/gift balance); quote requests from cart or
product, admin priced response with discount/shipping/tax/expiry,
customer accept converts to an order at quoted prices (stock
reserved, optional company credit + PO number); quantity tier pricing
(fixed or percent, scoped to group/company/everyone) inside the
pricing engine; purchase-order number at checkout; company-credit
payment method offered only to members of companies with a limit,
outstanding/available tracking, invoice on placement, due dates,
due-soon + overdue reminders and overdue flagging in account/admin.
Demo seed adds 500 welcome points, Demo Trading Co (customer buys,
approver@example.com approves, credit + threshold set, wholesale
group), two quantity tiers and a priced quote. Packages checked:
the facade has no `wallet` feature (feature list read in full), so
the points ledger is store domain like gift cards; facade `tenancy`
is per-tenant-database multi-tenancy, not buyer companies inside one
store — rejected; company roles live on membership rows because
facade `permission` roles are global and would leak across
companies. Built-ins: scheduler, mail, validation, settings store.
Limits: one company per user; approver/admin orders skip approval
(only buyer orders are gated); approval of a card order leaves it
unpaid pending (no payment link is generated); credit outstanding is
derived from unpaid credit orders (no separate credit ledger);
partial-refund loyalty reversal is proportional to refunded share;
UI typechecked/built, not browser-tested. 95/95 tests (9 new in
tests/loyalty_b2b.rs). Remaining Phase 6: marketplace, themes/PWA,
image search/AI assists, agent tools.

Phase 6c landed 2026-12-21 (multi-vendor marketplace): sellers apply
from the storefront, admin approves/suspends/rejects, approved
sellers get a public storefront page (`/sellers/{slug}`) and a
dashboard (own products CRUD scoped by seller_id, split orders,
earnings ledger, payouts, notifications, profile). Products carry
seller_id (null = house) + approval_status; seller products start
pending when the approval toggle is on (edits re-enter approval),
and pending/rejected/suspended-seller products are hidden from
listings, product pages, cart, checkout, API, feed and sitemap
(product/seller detail pages also bypass the shared response cache
so suspension takes effect immediately; `/seller` joined the
private no-cache surfaces). Commissions: per-seller override beats
category rate beats global setting, computed per order item on
payment (idempotent), snapshot rate/commission/earning on the item,
signed commission ledger mirroring seller balance; refunds reverse
earnings proportionally per line (cumulative target, exact on full
refund, balance floored at zero). Split orders: sellers see and
ship only their items (per-seller shipments with carrier/tracking),
main order status rolls up from all shipments; seller isolation is
test-proven (other sellers' products/orders/shipments are 404 or
refused). Payouts: minimum threshold, requested/approved amounts
hold against available balance (no double-spend), admin
approve/reject/pay with manual reference, conditional debit so the
balance never goes negative. Storefront: sold-by line on cards and
product page, sold-by filter on the shop, seller rating from
approved reviews of their products. Demo seed adds
seller@example.com (Demo Crafts, approved, 2 live products), a 12%
category commission and a paid seller order in the ledger; seed
re-verified idempotent on fresh SQLite (4 users, 15 products, 1
seller, balance 3696). Packages checked: the facade has no
marketplace/vendor/wallet feature and cashier 0.5 has no
Connect-style split payments or seller payouts, so commissions and
payouts are store domain in integer cents, paid manually until
cashier grows splits; built-ins/facade used: mail, settings store,
permission gate, activitylog. Limits: seller products are simple
products only (no variants/relations from the seller form); one
seller account per user; shipping charged once per order, not split
per seller; commission is on line totals (discounts not allocated
per line); refund reversal after payout floors at zero and records
the full reversal (shortfall is not carried as debt); listing pages
still use the shared response cache; UI typechecked/built, not
browser-tested. 100/100 tests (5 new in tests/marketplace.rs),
clippy/fmt clean, frontend types + build pass. Remaining Phase 6:
themes/PWA, image search/AI assists, agent tools.

Phase 6d landed 2026-12-21 (themes, PWA, MCP agent tools, admin
datagrid uniformity, final visual pass), completing Phase 6: two
built-in storefront themes (Atelier = original warm paper/moss/serif,
Harbor = cool white/slate/harbor-blue/sans with softer corners) as
token sets applied via CSS variables in the storefront and account
layouts; Admin -> Themes picker with swatches, store name, logo
text, announcement bar, accent/ink/paper hex overrides (validated),
per-channel theme assignment (`channels.theme_code`, seeded PK
channel runs Harbor) and an admin-session preview that the shared
response cache vetoes so guests never see it. PWA: manifest,
generated brand icons (192/512/maskable), service worker
(network-first pages, cache-first hashed assets/icons, never caches
api/admin/account/cart/checkout/seller), offline fallback page,
install prompt with dismissal memory. MCP agent tools at
`POST /api/mcp`: JSON-RPC 2.0 `initialize`/`ping`/`tools/list`/
`tools/call` with catalog_search, product_detail, order_lookup
(own orders; any order for admin + `orders:read`), inventory_check
and low_stock_list (admin + `inventory:read`), sales_summary
(admin + `orders:read`), authorized by the existing sanctum tokens
and abilities, documented in README and Admin -> Developers. The
facade `mcp` feature was checked but not adopted this slice: it
pulls a brand-new `rupirate-mcp` crate version that had never been
built in this workspace, so the store serves the MCP wire format
directly and can swap transport later. Admin datagrid uniformity:
shared `DataGrid` component (search, sort, persisted column
visibility, selection + mass actions, optional client pagination)
now drives products, orders, customers, reviews and subscribers,
with new bulk endpoints (reviews approve/reject/delete, customers
delete-keeping-admins, subscribers delete, selection CSV exports);
server search/filters/pagination stay where they already existed.
Final visual pass on the seeded store (headless Chromium, desktop
1440 + 390px): home, booking product, gift card, loyalty, B2B
quotes, seller dashboard, admin themes, admin dashboard, Harbor
preview home. Defect found and fixed: account-panel nav filled the
whole mobile viewport (content stranded below) — now behind a Menu
toggle like admin, and the account layout takes theme tokens;
announcement bar uses the theme sand token. Seed product images
are external URLs the sandbox cannot load, so screenshots show alt
text on placeholder surfaces (layout verified, image rendering
not). 104/104 tests (4 new in tests/phase6d.rs), clippy/fmt clean,
frontend types + build pass (pre-existing chunk-size warning).
Limits: theme changes reach cached public pages only when their
response-cache entry expires; MCP is single request/response (no
SSE stream, no resources/prompts); datagrid search/sort act on the
loaded page for server-paginated lists; image search/AI assists
from the original Phase 6 sketch were not built.

**API order placement addendum (2026-12-22):** `POST /api/v1/checkout/orders`
places an order from the caller's cart (bearer customer or guest
`X-Cart-Token`) through the same checkout engine as the storefront:
repricing, stock reservation, coupons, tax, loyalty points, gift cards,
B2B approval/credit and extension side effects all match web checkout.
Stripe returns `requires_payment: true` plus `checkout_url` (Stripe
Checkout session); offline methods return the pending/unpaid order and
send the confirmation email. Gateway failures return 502
`payment_gateway_error` and restore the cart and stock reservation.
Errors use the API `{error:{code,message}}` shape with codes
`cart_empty`, `invalid_address`, `shipping_unavailable`,
`payment_unavailable`, `coupon_invalid`, `gift_card_invalid`,
`checkout_rejected`. Covered in `tests/api_v1.rs` (offline order, cart
clearing, validation, Stripe redirect, gateway failure restore).

**Phase 6 complete.** All six phases are built locally; commit/push
still awaits Saad's word, and production hardening (real gateway
sandbox, live mail/queue, deployment, load/security) remains
separate work.

## Working rules
- Keep it under Rupirate: naming, docs and UI say Rupirate E-Store.
- Public docs describe Rupirate on its own terms: no third-party platform
  names or comparisons in the README, docs, or anything else committed.
- Prefer rupirate packages wherever one covers the need: check the
  package map above (and crates.io) before writing a feature by hand, and
  never rebuild in the store what a rupirate package already owns.
  Hand-roll only store-specific domain logic (catalog, orders, pricing).
- Same for the framework: use what Laravel for Rust supports built in
  (auth, validation, queues, mail, notifications, cache, filesystem,
  scheduling, broadcasting, search, feature flags, head/meta, etc. — see
  the installed framework docs) before adding a dependency or hand-rolling.
- Backward-compatible migrations; existing simple products keep selling at
  every phase.
- Money in integer cents until `rupirate-money` is verified for our needs;
  never floats for money.
- No AI attribution in commits; hooks in `.githooks/` (see AGENTS.md).
- Push only on Saad's word.
