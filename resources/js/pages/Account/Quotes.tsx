import { Head, Link, router } from '@inertiajs/react';
import { useState } from 'react';
import AccountLayout from '../../layouts/AccountLayout';
import { formatMoney } from '../../lib/money';

type QuoteItem = {
    id: number;
    name: string;
    sku?: string | null;
    quantity: number;
    requested_unit_price_cents: number;
    unit_price_cents?: number | null;
    line_total_cents: number;
};
type Quote = {
    id: number;
    number: string;
    status: string;
    message?: string | null;
    admin_note?: string | null;
    currency: string;
    subtotal_cents: number;
    discount_cents: number;
    shipping_cents: number;
    tax_cents: number;
    total_cents: number;
    valid_until?: string | null;
    order_id?: number | null;
    created_at?: string | null;
    items: QuoteItem[];
};

const statusLabel: Record<string, string> = {
    requested: 'Requested — awaiting pricing',
    quoted: 'Quoted — ready to accept',
    accepted: 'Accepted',
    rejected: 'Declined',
    expired: 'Expired',
    converted: 'Converted to order',
};

export default function AccountQuotes({
    quotes,
    creditAvailableCents,
}: {
    quotes: Quote[];
    creditAvailableCents?: number | null;
}) {
    const [poNumbers, setPoNumbers] = useState<Record<number, string>>({});
    const [useCredit, setUseCredit] = useState<Record<number, boolean>>({});

    return (
        <AccountLayout title="Quotes" active="quotes">
            <Head title="Quotes" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-5">
                <h2 className="font-serif text-2xl tracking-tight">Request a quote</h2>
                <p className="mt-2 max-w-2xl text-sm leading-7 text-[var(--color-muted)]">
                    Add what you need to your cart, then request a quote — we reply with priced terms and an expiry
                    date. Accepting a quote creates the order at the quoted prices.
                </p>
                <div className="mt-4 flex flex-wrap gap-3">
                    <Link
                        href="/cart"
                        className="rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                    >
                        Go to cart
                    </Link>
                    <button
                        type="button"
                        onClick={() => router.post('/account/quotes', {})}
                        className="rounded-full border border-[var(--color-line)] px-5 py-2.5 text-sm hover:border-[var(--color-ink)]"
                    >
                        Quote my current cart
                    </button>
                </div>
            </div>

            <div className="mt-6 space-y-6">
                {quotes.map((quote) => (
                    <div key={quote.id} className="rounded-[2px] border border-[var(--color-line)] bg-white">
                        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--color-line)] px-6 py-5">
                            <div>
                                <h3 className="font-serif text-2xl tracking-tight">{quote.number}</h3>
                                <p className="mt-0.5 text-sm text-[var(--color-muted)]">
                                    {statusLabel[quote.status] ?? quote.status}
                                    {quote.valid_until && quote.status === 'quoted'
                                        ? ` · valid until ${new Date(quote.valid_until).toLocaleDateString()}`
                                        : ''}
                                </p>
                            </div>
                            <p className="text-lg font-medium">{formatMoney(quote.total_cents, quote.currency)}</p>
                        </div>
                        <ul>
                            {quote.items.map((item) => (
                                <li
                                    key={item.id}
                                    className="flex flex-wrap items-center justify-between gap-3 border-t border-[var(--color-line)] px-6 py-3 text-sm first:border-t-0"
                                >
                                    <span>
                                        {item.name}
                                        <span className="text-[var(--color-muted)]"> · Qty {item.quantity}</span>
                                    </span>
                                    <span className="text-[var(--color-muted)]">
                                        {item.unit_price_cents != null
                                            ? `${formatMoney(item.unit_price_cents, quote.currency)} each`
                                            : `listed ${formatMoney(item.requested_unit_price_cents, quote.currency)} each`}
                                        {' · '}
                                        <span className="text-[var(--color-ink)]">
                                            {formatMoney(item.line_total_cents, quote.currency)}
                                        </span>
                                    </span>
                                </li>
                            ))}
                        </ul>
                        {(quote.discount_cents > 0 || quote.shipping_cents > 0 || quote.tax_cents > 0) && (
                            <p className="border-t border-[var(--color-line)] px-6 py-3 text-sm text-[var(--color-muted)]">
                                Subtotal {formatMoney(quote.subtotal_cents, quote.currency)}
                                {quote.discount_cents > 0
                                    ? ` · discount -${formatMoney(quote.discount_cents, quote.currency)}`
                                    : ''}
                                {quote.shipping_cents > 0
                                    ? ` · shipping ${formatMoney(quote.shipping_cents, quote.currency)}`
                                    : ''}
                                {quote.tax_cents > 0 ? ` · tax ${formatMoney(quote.tax_cents, quote.currency)}` : ''}
                            </p>
                        )}
                        {quote.admin_note && (
                            <p className="border-t border-[var(--color-line)] px-6 py-3 text-sm text-[var(--color-muted)]">
                                Note from the store: {quote.admin_note}
                            </p>
                        )}
                        {quote.status === 'quoted' && (
                            <div className="flex flex-wrap items-center gap-3 border-t border-[var(--color-line)] px-6 py-4">
                                <input
                                    value={poNumbers[quote.id] ?? ''}
                                    onChange={(e) => setPoNumbers((v) => ({ ...v, [quote.id]: e.target.value }))}
                                    placeholder="Purchase order number (optional)"
                                    className="min-w-0 flex-1 rounded-[2px] border border-[var(--color-line)] bg-[var(--color-paper)] px-3 py-2.5 text-sm"
                                />
                                {creditAvailableCents != null && (
                                    <label className="flex items-center gap-2 text-sm">
                                        <input
                                            type="checkbox"
                                            checked={useCredit[quote.id] ?? false}
                                            onChange={(e) =>
                                                setUseCredit((v) => ({ ...v, [quote.id]: e.target.checked }))
                                            }
                                            className="h-4 w-4 accent-[var(--color-moss)]"
                                        />
                                        Pay on company credit ({formatMoney(creditAvailableCents)} available)
                                    </label>
                                )}
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post(`/account/quotes/${quote.id}/accept`, {
                                            use_credit: useCredit[quote.id] ?? false,
                                            purchase_order_number: poNumbers[quote.id] || null,
                                        })
                                    }
                                    className="rounded-full bg-[var(--color-moss)] px-5 py-2.5 text-sm font-medium text-white"
                                >
                                    Accept quote
                                </button>
                                <button
                                    type="button"
                                    onClick={() => router.post(`/account/quotes/${quote.id}/reject`)}
                                    className="text-[var(--color-clay)] underline underline-offset-4"
                                >
                                    Decline
                                </button>
                            </div>
                        )}
                        {quote.status === 'converted' && quote.order_id && (
                            <p className="border-t border-[var(--color-line)] px-6 py-3 text-sm">
                                <Link
                                    href={`/account/orders/${quote.order_id}`}
                                    className="text-[var(--color-moss)] underline underline-offset-4"
                                >
                                    View the order
                                </Link>
                            </p>
                        )}
                    </div>
                ))}
                {quotes.length === 0 && (
                    <p className="rounded-[2px] border border-[var(--color-line)] bg-white px-6 py-8 text-sm text-[var(--color-muted)]">
                        No quotes yet.
                    </p>
                )}
            </div>
        </AccountLayout>
    );
}
