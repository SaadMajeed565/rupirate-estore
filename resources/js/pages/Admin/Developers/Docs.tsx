import { cardClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { developersTabs } from '../../../components/admin/hubs';

function Section({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className={`${cardClass} p-6 sm:p-7`}>
            <h2 className="mb-4 font-serif text-2xl tracking-tight">{title}</h2>
            <div className="space-y-3 text-sm leading-6 text-[var(--color-muted)]">{children}</div>
        </section>
    );
}

function Code({ children }: { children: string }) {
    return (
        <pre className="overflow-x-auto rounded-[2px] bg-paper px-4 py-3 font-mono text-[13px] leading-6 text-[var(--color-ink)]">
            {children}
        </pre>
    );
}

function Endpoints({ rows }: { rows: [string, string, string][] }) {
    return (
        <div className="overflow-x-auto">
            <table className="w-full min-w-[640px] text-left text-sm">
                <thead className="text-xs tracking-wide uppercase">
                    <tr>
                        <th className="py-2 pr-4 font-medium">Method</th>
                        <th className="py-2 pr-4 font-medium">Path</th>
                        <th className="py-2 font-medium">Notes</th>
                    </tr>
                </thead>
                <tbody>
                    {rows.map(([method, path, notes]) => (
                        <tr key={`${method} ${path}`} className="border-t border-[var(--color-line)]">
                            <td className="py-2.5 pr-4 font-mono text-[13px] font-medium text-[var(--color-ink)]">
                                {method}
                            </td>
                            <td className="py-2.5 pr-4 font-mono text-[13px]">{path}</td>
                            <td className="py-2.5">{notes}</td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}

export default function Docs({ abilities, events }: { abilities: string[]; events: string[] }) {
    return (
        <AdminLayout title="Developers" active="developers">
            <AdminTabs tabs={developersTabs} active="docs" label="Developers" />
            <div className="mb-6">
                <h2 className="font-serif text-2xl text-[var(--color-ink)]">REST API v1</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Base path <code className="font-mono">/api/v1</code>. Money is integer cents in the base currency;
                    display-currency conversions ride along where the storefront shows them.
                </p>
            </div>

            <div className="max-w-5xl space-y-6">
                <Section title="Responses, pagination, errors">
                    <p>
                        Success is <code className="font-mono">{'{ "data": ... }'}</code>; lists add{' '}
                        <code className="font-mono">meta</code> with current_page, per_page, total and last_page. Send{' '}
                        <code className="font-mono">?page=2&amp;per_page=50</code> (per_page caps at 100).
                    </p>
                    <p>
                        Handler errors are{' '}
                        <code className="font-mono">{'{ "error": { "code": "...", "message": "..." } }'}</code> with a
                        matching HTTP status. Validation failures return 422 with{' '}
                        <code className="font-mono">{'{ "message": ..., "errors": { "field": ["..."] } }'}</code>.
                    </p>
                    <p>
                        Rate limits: storefront routes 120 requests/minute per client, authenticated routes a further
                        300/minute per user. Responses carry X-RateLimit-Limit and X-RateLimit-Remaining; excess returns
                        429.
                    </p>
                </Section>

                <Section title="Authentication">
                    <p>
                        Storefront reads work as a guest. Send a bearer token to get that customer&apos;s group and
                        price-rule pricing, their cart and their orders. An invalid token is a 401, never a silent guest
                        downgrade.
                    </p>
                    <Code>{`curl https://your-store.example/api/v1/products \\
  -H "Authorization: Bearer <token>"`}</Code>
                    <p>
                        Admin endpoints need a token issued on the API tokens page with the matching ability, and the
                        token&apos;s account must be an admin. Abilities: {abilities.join(', ')}.
                    </p>
                </Section>

                <Section title="Storefront endpoints">
                    <Endpoints
                        rows={[
                            [
                                'GET',
                                '/api/v1/products',
                                'Filters: q (search), category (slug), category_id, brand_id, product_type, featured, sort (price_asc, price_desc, name)',
                            ],
                            [
                                'GET',
                                '/api/v1/products/{slug-or-id}',
                                'Detail with active variants, priced for the token user',
                            ],
                            ['GET', '/api/v1/categories', 'Active, channel-visible categories'],
                            ['GET', '/api/v1/categories/{slug-or-id}', 'One category'],
                            ['POST', '/api/v1/cart', 'Create a cart. Guests get a cart_token, shown once'],
                            ['GET', '/api/v1/cart', 'Current cart (bearer token, or X-Cart-Token header)'],
                            [
                                'POST',
                                '/api/v1/cart/items',
                                '{ product_id, variant_id?, quantity, components? } — grouped products take components',
                            ],
                            ['PATCH', '/api/v1/cart/items/{id}', '{ quantity } — 0 removes the line; stock caps apply'],
                            ['DELETE', '/api/v1/cart/items/{id}', 'Remove one line'],
                            ['DELETE', '/api/v1/cart', 'Clear the cart'],
                            [
                                'POST',
                                '/api/v1/checkout/quote',
                                '{ country?, state?, postal_code?, shipping_method_code?, coupon_code? } — totals, shipping quotes, tax, payment methods; places no order',
                            ],
                            [
                                'POST',
                                '/api/v1/checkout/orders',
                                '{ name, email, line1, city, postal_code, country?, shipping_method_code?, payment_method?, coupon_code?, gift_card_code?, loyalty_points?, purchase_order_number? } — places the order from the cart; returns the order plus requires_payment and checkout_url (Stripe) when online payment is due',
                            ],
                            ['GET', '/api/v1/orders', 'Bearer token required; only the token customer\u2019s orders'],
                            ['GET', '/api/v1/orders/{id}', 'One own order with items'],
                        ]}
                    />
                    <Code>{`# Guest cart flow
curl -X POST https://your-store.example/api/v1/cart
# -> { "data": { "id": 7, "cart_token": "...", "items": [], ... } }

curl -X POST https://your-store.example/api/v1/cart/items \\
  -H "X-Cart-Token: <cart_token>" -H "Content-Type: application/json" \\
  -d '{ "product_id": 12, "quantity": 2 }'

curl -X POST https://your-store.example/api/v1/checkout/quote \\
  -H "X-Cart-Token: <cart_token>" -H "Content-Type: application/json" \\
  -d '{ "country": "PK", "coupon_code": "WELCOME10" }'

curl -X POST https://your-store.example/api/v1/checkout/orders \\
  -H "X-Cart-Token: <cart_token>" -H "Content-Type: application/json" \\
  -d '{ "name": "Taylor", "email": "taylor@example.com", "line1": "1 Main St",
        "city": "Austin", "postal_code": "78701", "country": "US",
        "payment_method": "bank_transfer" }'`}</Code>
                </Section>

                <Section title="Admin endpoints">
                    <Endpoints
                        rows={[
                            [
                                'GET',
                                '/api/v1/admin/products',
                                'products:read — q, category_id, status filters; catalogue prices',
                            ],
                            ['GET', '/api/v1/admin/products/{id}', 'products:read — with all variants'],
                            [
                                'POST',
                                '/api/v1/admin/products',
                                'products:write — category_id, name, slug, price_cents required; stock seeds inventory',
                            ],
                            [
                                'PUT/PATCH',
                                '/api/v1/admin/products/{id}',
                                'products:write — partial update; slug changes leave a redirect; fires product.updated',
                            ],
                            ['DELETE', '/api/v1/admin/products/{id}', 'products:write'],
                            ['GET', '/api/v1/admin/categories', 'categories:read'],
                            ['GET', '/api/v1/admin/categories/{id}', 'categories:read'],
                            [
                                'POST',
                                '/api/v1/admin/categories',
                                'categories:write — name, slug required; parent cycles rejected',
                            ],
                            ['PUT/PATCH', '/api/v1/admin/categories/{id}', 'categories:write — partial update'],
                            [
                                'DELETE',
                                '/api/v1/admin/categories/{id}',
                                'categories:write — refused while products use it',
                            ],
                            ['GET', '/api/v1/admin/orders', 'orders:read — status, payment_status, q filters'],
                            ['GET', '/api/v1/admin/orders/{id}', 'orders:read — with items'],
                            [
                                'PUT/PATCH',
                                '/api/v1/admin/orders/{id}',
                                'orders:write — { status?, payment_status?, notes? }; paid/cancel keep stock invariants; shipped/completed are shipment-derived',
                            ],
                            ['GET', '/api/v1/admin/customers', 'customers:read — q filter; no secrets ever returned'],
                            ['GET', '/api/v1/admin/customers/{id}', 'customers:read'],
                            [
                                'PUT/PATCH',
                                '/api/v1/admin/customers/{id}',
                                'customers:write — name, phone, customer_group_id only',
                            ],
                            [
                                'GET',
                                '/api/v1/admin/inventory',
                                'inventory:read — product_id, variant_id, source_id filters',
                            ],
                            ['GET', '/api/v1/admin/inventory/sources', 'inventory:read'],
                            [
                                'POST',
                                '/api/v1/admin/inventory/adjust',
                                'inventory:write — { product_id, variant_id?, source_id?, delta | quantity, reason? } through the movement ledger',
                            ],
                        ]}
                    />
                    <Code>{`curl -X PATCH https://your-store.example/api/v1/admin/orders/42 \\
  -H "Authorization: Bearer <admin token>" -H "Content-Type: application/json" \\
  -d '{ "payment_status": "paid" }'`}</Code>
                </Section>

                <Section title="Webhooks">
                    <p>
                        Events: {events.join(', ')}. The admin test ping sends{' '}
                        <code className="font-mono">webhook.test</code>. Deliveries are queued, retried with backoff (5
                        attempts by default) and logged on the Webhooks page.
                    </p>
                    <p>
                        Headers: <code className="font-mono">x-webhook-id</code> (stable across attempts — deduplicate
                        on it), <code className="font-mono">x-webhook-event</code>, and{' '}
                        <code className="font-mono">x-webhook-signature</code> as{' '}
                        <code className="font-mono">t=&lt;unix&gt;,v1=&lt;hex&gt;</code>. The signature is HMAC-SHA256,
                        keyed with the endpoint secret, over the timestamp, delivery id, event and raw payload bytes.
                        Verify with a constant-time compare and reject stale timestamps.
                    </p>
                    <Code>{`{
  "id": "dlv_...",
  "event": "order.paid",
  "created_at": "2026-12-21 18:30:00",
  "data": { "order": { "id": 42, "number": "ORD-1042", "total_cents": 12900, "items": [...] } }
}`}</Code>
                    <p>
                        Destinations must be public HTTPS by default; redirects are never followed. Local receivers need
                        the server&apos;s webhook send policy relaxed in its environment.
                    </p>
                </Section>

                <Section title="MCP agent tools">
                    <p>
                        <code className="font-mono">POST /api/mcp</code> speaks Model Context Protocol over JSON-RPC 2.0
                        (<code className="font-mono">initialize</code>, <code className="font-mono">ping</code>,{' '}
                        <code className="font-mono">tools/list</code>, <code className="font-mono">tools/call</code>).
                        Authenticate with the same sanctum bearer token as the REST API; issue one under API tokens with
                        the abilities the agent needs.
                    </p>
                    <Endpoints
                        rows={[
                            ['TOOL', 'catalog_search', 'Search active products. Any valid token.'],
                            ['TOOL', 'product_detail', 'Product + variants by slug or id. Any valid token.'],
                            ['TOOL', 'order_lookup', 'Own orders; any order with an admin token holding orders:read.'],
                            ['TOOL', 'inventory_check', 'Stock by SKU or product id. Admin token with inventory:read.'],
                            ['TOOL', 'low_stock_list', 'Products at/below threshold. Admin token with inventory:read.'],
                            [
                                'TOOL',
                                'sales_summary',
                                'Orders + revenue for the last N days. Admin token with orders:read.',
                            ],
                        ]}
                    />
                    <Code>{`curl -X POST https://your-store.example/api/mcp \
  -H "Authorization: Bearer <token>" \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"low_stock_list","arguments":{"limit":10}}}'`}</Code>
                    <p>
                        Money in tool results is integer cents in the base currency. Tool failures return MCP isError
                        results, never stack traces.
                    </p>
                </Section>
            </div>
        </AdminLayout>
    );
}
