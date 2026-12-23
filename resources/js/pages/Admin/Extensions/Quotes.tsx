import { Head, router } from '@inertiajs/react';
import { formatDateShort } from '../../../lib/date';
import { useState } from 'react';
import { inputClass, primaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatMoney } from '../../../lib/money';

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
    company_name?: string | null;
    customer_name: string;
    customer_email: string;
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
    items: QuoteItem[];
};

function QuoteCard({ quote }: { quote: Quote }) {
    const [prices, setPrices] = useState<Record<number, string>>(() =>
        Object.fromEntries(
            quote.items.map((item) => [
                item.id,
                String((item.unit_price_cents ?? item.requested_unit_price_cents) / 100),
            ]),
        ),
    );
    const [discount, setDiscount] = useState(String(quote.discount_cents / 100));
    const [shipping, setShipping] = useState(String(quote.shipping_cents / 100));
    const [tax, setTax] = useState(String(quote.tax_cents / 100));
    const [validDays, setValidDays] = useState('14');
    const [note, setNote] = useState(quote.admin_note ?? '');
    const actionable = quote.status === 'requested' || quote.status === 'quoted';

    const subtotal = quote.items.reduce(
        (sum, item) => sum + Math.round(Number(prices[item.id] || 0) * 100) * item.quantity,
        0,
    );
    const total =
        subtotal -
        Math.round(Number(discount || 0) * 100) +
        Math.round(Number(shipping || 0) * 100) +
        Math.round(Number(tax || 0) * 100);

    return (
        <div className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-5">
            <div className="flex flex-wrap items-baseline justify-between gap-3">
                <h3 className="font-serif text-2xl tracking-tight">{quote.number}</h3>
                <p className="text-sm text-[var(--color-muted)]">
                    {quote.status}
                    {quote.company_name ? ` · ${quote.company_name}` : ''} · {quote.customer_name} (
                    {quote.customer_email})
                    {quote.valid_until ? ` · valid until ${formatDateShort(quote.valid_until)}` : ''}
                </p>
            </div>
            {quote.message && <p className="mt-2 text-sm text-[var(--color-muted)]">“{quote.message}”</p>}
            <ul className="mt-4 space-y-2">
                {quote.items.map((item) => (
                    <li key={item.id} className="flex flex-wrap items-center justify-between gap-3 text-sm">
                        <span>
                            {item.name}
                            <span className="text-[var(--color-muted)]">
                                {' '}
                                · Qty {item.quantity} · listed{' '}
                                {formatMoney(item.requested_unit_price_cents, quote.currency)} each
                            </span>
                        </span>
                        {actionable ? (
                            <span className="flex items-center gap-2">
                                <span className="text-[var(--color-muted)]">Unit price</span>
                                <input
                                    type="number"
                                    min={0}
                                    step="0.01"
                                    value={prices[item.id] ?? ''}
                                    onChange={(e) => setPrices((v) => ({ ...v, [item.id]: e.target.value }))}
                                    className="w-28 rounded-[2px] border border-[var(--color-line)] px-2 py-1.5 text-sm"
                                />
                            </span>
                        ) : (
                            <span>
                                {item.unit_price_cents != null
                                    ? `${formatMoney(item.unit_price_cents, quote.currency)} each · `
                                    : ''}
                                {formatMoney(item.line_total_cents, quote.currency)}
                            </span>
                        )}
                    </li>
                ))}
            </ul>
            {actionable ? (
                <>
                    <div className="mt-4 grid grid-cols-2 gap-3 lg:grid-cols-4">
                        <label className="text-xs text-[var(--color-muted)]">
                            Discount
                            <input
                                type="number"
                                min={0}
                                step="0.01"
                                value={discount}
                                onChange={(e) => setDiscount(e.target.value)}
                                className={inputClass}
                            />
                        </label>
                        <label className="text-xs text-[var(--color-muted)]">
                            Shipping
                            <input
                                type="number"
                                min={0}
                                step="0.01"
                                value={shipping}
                                onChange={(e) => setShipping(e.target.value)}
                                className={inputClass}
                            />
                        </label>
                        <label className="text-xs text-[var(--color-muted)]">
                            Tax
                            <input
                                type="number"
                                min={0}
                                step="0.01"
                                value={tax}
                                onChange={(e) => setTax(e.target.value)}
                                className={inputClass}
                            />
                        </label>
                        <label className="text-xs text-[var(--color-muted)]">
                            Valid for (days)
                            <input
                                type="number"
                                min={1}
                                max={365}
                                value={validDays}
                                onChange={(e) => setValidDays(e.target.value)}
                                className={inputClass}
                            />
                        </label>
                        <input
                            value={note}
                            onChange={(e) => setNote(e.target.value)}
                            placeholder="Note to the customer (optional)"
                            className={`${inputClass} col-span-2 lg:col-span-4`}
                        />
                    </div>
                    <div className="mt-4 flex flex-wrap items-center gap-3">
                        <span className="text-sm font-medium">Total {formatMoney(total, quote.currency)}</span>
                        <button
                            type="button"
                            onClick={() =>
                                router.post(
                                    `/admin/extensions/quotes/${quote.id}`,
                                    {
                                        action: 'quote',
                                        item_ids: quote.items.map((item) => item.id),
                                        unit_prices_cents: quote.items.map((item) =>
                                            Math.round(Number(prices[item.id] || 0) * 100),
                                        ),
                                        discount_cents: Math.round(Number(discount || 0) * 100),
                                        shipping_cents: Math.round(Number(shipping || 0) * 100),
                                        tax_cents: Math.round(Number(tax || 0) * 100),
                                        valid_days: Number(validDays),
                                        admin_note: note || null,
                                    },
                                    { preserveScroll: true },
                                )
                            }
                            className={primaryButtonClass}
                        >
                            Send quote
                        </button>
                        <button
                            type="button"
                            onClick={() =>
                                router.post(
                                    `/admin/extensions/quotes/${quote.id}`,
                                    {
                                        action: 'reject',
                                        admin_note: note || null,
                                    },
                                    { preserveScroll: true },
                                )
                            }
                            className="text-[var(--color-clay)] underline underline-offset-4"
                        >
                            Reject request
                        </button>
                    </div>
                </>
            ) : (
                <p className="mt-3 text-sm text-[var(--color-muted)]">
                    Total {formatMoney(quote.total_cents, quote.currency)}
                    {quote.order_id ? (
                        <>
                            {' · '}
                            <a href={`/admin/orders/${quote.order_id}`} className="underline underline-offset-4">
                                View order
                            </a>
                        </>
                    ) : null}
                </p>
            )}
        </div>
    );
}

export default function AdminQuotes({ quotes }: { quotes: Quote[] }) {
    return (
        <AdminLayout title="Quotes" active="quotes">
            <Head title="Admin Quotes" />
            <div className="space-y-6">
                {quotes.map((quote) => (
                    <QuoteCard key={quote.id} quote={quote} />
                ))}
                {quotes.length === 0 && (
                    <p className="rounded-[2px] border border-[var(--color-line)] bg-surface px-6 py-8 text-sm text-[var(--color-muted)]">
                        No quote requests yet.
                    </p>
                )}
            </div>
        </AdminLayout>
    );
}
