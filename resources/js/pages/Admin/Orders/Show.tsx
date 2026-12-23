import { Head, Link, router, useForm } from '@inertiajs/react';
import { ArrowLeft, ArrowRight } from 'lucide-react';
import StatusBadge from '../../../components/admin/StatusBadge';
import {
    FormField,
    cardClass,
    inputClass,
    primaryButtonClass,
    secondaryButtonClass,
    selectClass,
} from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/date';
import { formatMoney } from '../../../lib/money';
import type { Customer, Order, OrderItem, OrderStatus, PaymentStatus, SalesWorkspace } from '../../../types';
import { AdminSalesWorkspace } from '../../../components/SalesWorkspace';
import { orderStatusTone, paymentStatusTone } from '../../../lib/status';

type Props = {
    order: Order;
    items: OrderItem[];
    customer?: Customer | null;
    orderStatuses: string[];
    paymentStatuses: string[];
    workspace: SalesWorkspace;
};

function capitalize(value: string): string {
    return value.charAt(0).toUpperCase() + value.slice(1);
}

export default function AdminOrderShow({ order, items, customer, orderStatuses, paymentStatuses, workspace }: Props) {
    const form = useForm({
        status: order.status,
        payment_status: order.payment_status,
        notes: order.notes ?? '',
    });

    function submit(e: React.FormEvent) {
        e.preventDefault();
        form.post(`/admin/orders/${order.id}`, { preserveScroll: true });
    }

    const currency = order.currency ?? 'USD';
    const shippedQty = workspace.shipmentItems.reduce((sum, line) => sum + line.quantity, 0);
    const orderedQty = items.reduce((sum, item) => sum + item.quantity, 0);
    const shipIsPrimary = order.payment_status === 'paid' && order.status !== 'cancelled' && shippedQty < orderedQty;
    const nextStep =
        order.status === 'cancelled'
            ? 'None — cancelled'
            : order.payment_status !== 'paid'
              ? 'Collect payment'
              : shippedQty < orderedQty
                ? 'Ship remaining items'
                : order.status === 'completed' || order.status === 'delivered'
                  ? 'None — complete'
                  : 'Confirm delivery';

    function markPaid() {
        router.post(
            `/admin/orders/${order.id}`,
            { status: form.data.status, payment_status: 'paid', notes: form.data.notes },
            { preserveScroll: true },
        );
    }

    return (
        <AdminLayout
            title={`Order ${order.number}`}
            active="orders"
            actions={
                <Link
                    href="/admin/orders"
                    className="inline-flex items-center rounded-full border border-[var(--color-line)] bg-surface px-4 py-2.5 text-sm text-[var(--color-ink)] transition hover:bg-paper"
                >
                    <span className="inline-flex items-center gap-1.5">
                        <ArrowLeft size={15} strokeWidth={1.8} />
                        All orders
                    </span>
                </Link>
            }
        >
            <Head title={`Order ${order.number}`} />

            <section className={`${cardClass} mb-4 p-5 sm:p-6`} aria-label="Order summary">
                <div className="flex flex-wrap items-center gap-x-5 gap-y-3">
                    <div>
                        <p className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">Total</p>
                        <p className="mt-0.5 font-serif text-3xl tracking-tight">
                            {formatMoney(order.total_cents, currency)}
                        </p>
                    </div>
                    <div className="flex flex-wrap items-center gap-2">
                        <StatusBadge tone={orderStatusTone(order.status)}>
                            {capitalize(order.status.replace(/_/g, ' '))}
                        </StatusBadge>
                        <StatusBadge tone={paymentStatusTone(order.payment_status)}>
                            Payment {order.payment_status.replace(/_/g, ' ')}
                        </StatusBadge>
                    </div>
                    <dl className="flex flex-wrap gap-x-6 gap-y-2 text-sm">
                        <div>
                            <dt className="text-xs text-[var(--color-muted)]">Customer</dt>
                            <dd className="font-medium">{order.customer_name}</dd>
                        </div>
                        <div>
                            <dt className="text-xs text-[var(--color-muted)]">Placed</dt>
                            <dd>{formatDate(order.created_at)}</dd>
                        </div>
                        {order.payment_method_title && (
                            <div>
                                <dt className="text-xs text-[var(--color-muted)]">Payment method</dt>
                                <dd>{order.payment_method_title}</dd>
                            </div>
                        )}
                        <div>
                            <dt className="text-xs text-[var(--color-muted)]">Next step</dt>
                            <dd className="font-medium">{nextStep}</dd>
                        </div>
                    </dl>
                </div>
            </section>

            <div className="sticky top-0 z-20 mb-6 space-y-2 bg-[var(--color-paper)]/95 py-2 backdrop-blur">
                <div className="flex flex-wrap items-center gap-2" aria-label="Order actions">
                    {order.payment_status !== 'paid' && order.status !== 'cancelled' && (
                        <button
                            type="button"
                            onClick={markPaid}
                            disabled={form.processing}
                            className={primaryButtonClass}
                        >
                            Mark paid
                        </button>
                    )}
                    <a href="#shipments" className={shipIsPrimary ? primaryButtonClass : secondaryButtonClass}>
                        Ship items
                    </a>
                    <a href="#refunds" className={secondaryButtonClass}>
                        Refund
                    </a>
                    {workspace.invoices[0] ? (
                        <a
                            href={`/admin/orders/${order.id}/invoices/${workspace.invoices[0].id}/pdf`}
                            className={secondaryButtonClass}
                        >
                            Invoice PDF
                        </a>
                    ) : (
                        <a href="#invoices" className={secondaryButtonClass}>
                            Create invoice
                        </a>
                    )}
                    <a href="#history" className={secondaryButtonClass}>
                        Add comment
                    </a>
                </div>
                <nav aria-label="Order sections" className="flex flex-wrap gap-x-4 gap-y-1 text-sm">
                    {[
                        ['items', 'Items'],
                        ['customer', 'Customer'],
                        ['invoices', 'Invoices'],
                        ['shipments', 'Shipments'],
                        ['refunds', 'Refunds'],
                        ['returns', 'Returns'],
                        ['transactions', 'Transactions'],
                        ['history', 'History'],
                        ['update', 'Update order'],
                    ].map(([id, labelText]) => (
                        <a
                            key={id}
                            href={`#${id}`}
                            className="text-[var(--color-moss)] underline-offset-4 hover:underline"
                        >
                            {labelText}
                        </a>
                    ))}
                </nav>
            </div>

            <div className="grid gap-6 xl:grid-cols-[1.15fr_0.85fr]">
                <div className="space-y-6">
                    <section id="items" className={`${cardClass} scroll-mt-36`}>
                        <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-5">
                            <div>
                                <h2 className="font-serif text-2xl tracking-tight">Items</h2>
                                <p className="mt-1 text-sm text-[var(--color-muted)]">
                                    {items.length} {items.length === 1 ? 'line item' : 'line items'}
                                </p>
                            </div>
                        </div>
                        <div className="divide-y divide-[var(--color-line)]">
                            {items.length === 0 ? (
                                <p className="px-6 py-8 text-sm text-[var(--color-muted)]">This order has no items.</p>
                            ) : (
                                items.map((item) => (
                                    <div
                                        key={item.id}
                                        className="flex items-center justify-between gap-4 px-6 py-4 text-sm"
                                    >
                                        <div className="min-w-0">
                                            <p className="font-medium text-[var(--color-ink)]">{item.product_name}</p>
                                            <p className="mt-1 text-xs text-[var(--color-muted)]">
                                                Qty {item.quantity} × {formatMoney(item.unit_price_cents, currency)}
                                            </p>
                                        </div>
                                        <p className="shrink-0 font-medium">
                                            {formatMoney(item.line_total_cents, currency)}
                                        </p>
                                    </div>
                                ))
                            )}
                        </div>
                        <div className="space-y-3 border-t border-[var(--color-line)] px-6 py-5 text-sm">
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">Subtotal</span>
                                <span>{formatMoney(order.subtotal_cents, currency)}</span>
                            </div>
                            <div className="flex justify-between">
                                <span className="text-[var(--color-muted)]">
                                    Shipping{order.shipping_method_title ? ` (${order.shipping_method_title})` : ''}
                                </span>
                                <span>
                                    {order.shipping_cents === 0 ? 'Free' : formatMoney(order.shipping_cents, currency)}
                                </span>
                            </div>
                            {(order.rule_discount_cents ?? 0) > 0 && (
                                <div className="flex justify-between text-[var(--color-moss)]">
                                    <span>Price-rule discount</span>
                                    <span>-{formatMoney(order.rule_discount_cents ?? 0, currency)}</span>
                                </div>
                            )}
                            {(order.discount_cents ?? 0) > 0 && (
                                <div className="flex justify-between text-[var(--color-moss)]">
                                    <span>Coupon{order.coupon_code ? ` (${order.coupon_code})` : ''}</span>
                                    <span>-{formatMoney(order.discount_cents ?? 0, currency)}</span>
                                </div>
                            )}
                            {(order.tax_cents ?? 0) > 0 && (
                                <div className="flex justify-between">
                                    <span className="text-[var(--color-muted)]">
                                        Tax{order.tax_inclusive ? ' (included)' : ''}
                                    </span>
                                    <span>{formatMoney(order.tax_cents ?? 0, currency)}</span>
                                </div>
                            )}
                            {order.display_currency && order.display_currency !== currency && (
                                <div className="flex justify-between">
                                    <span className="text-[var(--color-muted)]">
                                        Paid display ({order.display_currency} @ {order.exchange_rate})
                                    </span>
                                    <span>{formatMoney(order.display_total_cents ?? 0, order.display_currency)}</span>
                                </div>
                            )}
                            {order.payment_method_title && (
                                <div className="flex justify-between">
                                    <span className="text-[var(--color-muted)]">Payment method</span>
                                    <span>{order.payment_method_title}</span>
                                </div>
                            )}
                            <div className="flex justify-between border-t border-[var(--color-line)] pt-3 text-base font-medium">
                                <span>Total</span>
                                <span>{formatMoney(order.total_cents, currency)}</span>
                            </div>
                        </div>
                    </section>

                    <div className="grid gap-6 md:grid-cols-2">
                        <section id="customer" className={`${cardClass} scroll-mt-36 p-6`}>
                            <h2 className="font-serif text-2xl tracking-tight">Customer</h2>
                            <dl className="mt-4 space-y-3 text-sm">
                                <div>
                                    <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                        Name
                                    </dt>
                                    <dd className="mt-1">{order.customer_name}</dd>
                                </div>
                                <div>
                                    <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                        Email
                                    </dt>
                                    <dd className="mt-1 break-all">{order.customer_email}</dd>
                                </div>
                                <div>
                                    <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                        Account
                                    </dt>
                                    <dd className="mt-1">
                                        {customer ? (
                                            <Link
                                                href={`/admin/customers/${customer.id}`}
                                                className="text-[var(--color-moss)] underline underline-offset-4"
                                            >
                                                <span className="inline-flex items-center gap-1">
                                                    View customer profile <ArrowRight size={13} strokeWidth={1.8} />
                                                </span>
                                            </Link>
                                        ) : (
                                            <span className="text-[var(--color-muted)]">Guest checkout</span>
                                        )}
                                    </dd>
                                </div>
                            </dl>
                        </section>

                        <section className={`${cardClass} p-6`}>
                            <h2 className="font-serif text-2xl tracking-tight">Shipping address</h2>
                            {order.shipping_address ? (
                                <p className="mt-4 text-sm leading-7 whitespace-pre-line text-[var(--color-ink)]">
                                    {order.shipping_address}
                                </p>
                            ) : (
                                <p className="mt-4 text-sm text-[var(--color-muted)]">No shipping address provided.</p>
                            )}
                        </section>
                    </div>

                    <AdminSalesWorkspace order={order} items={items} workspace={workspace} />

                    <section className={`${cardClass} p-6`}>
                        <h2 className="font-serif text-2xl tracking-tight">Payment details</h2>
                        <dl className="mt-4 grid gap-4 text-sm sm:grid-cols-2">
                            <div>
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                    Currency
                                </dt>
                                <dd className="mt-1">{currency}</dd>
                            </div>
                            <div>
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                    Updated
                                </dt>
                                <dd className="mt-1">{formatDate(order.updated_at)}</dd>
                            </div>
                            <div className="sm:col-span-2">
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                    Stripe checkout session
                                </dt>
                                <dd className="mt-1 font-mono text-xs break-all text-[var(--color-muted)]">
                                    {order.stripe_checkout_session_id || '—'}
                                </dd>
                            </div>
                            <div className="sm:col-span-2">
                                <dt className="text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase">
                                    Stripe payment intent
                                </dt>
                                <dd className="mt-1 font-mono text-xs break-all text-[var(--color-muted)]">
                                    {order.stripe_payment_intent_id || '—'}
                                </dd>
                            </div>
                        </dl>
                    </section>
                </div>

                <div className="space-y-6">
                    <form id="update" onSubmit={submit} className={`${cardClass} scroll-mt-36 p-6`}>
                        <h2 className="font-serif text-2xl tracking-tight">Update order</h2>
                        <p className="mt-1 text-sm text-[var(--color-muted)]">
                            Changes are recorded in the activity log.
                        </p>
                        <div className="mt-5 grid gap-4">
                            <FormField label="Order status" error={form.errors.status}>
                                <select
                                    value={form.data.status}
                                    onChange={(e) => form.setData('status', e.target.value as OrderStatus)}
                                    className={selectClass}
                                >
                                    {orderStatuses.map((status) => (
                                        <option key={status} value={status}>
                                            {capitalize(status.replace(/_/g, ' '))}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField label="Payment status" error={form.errors.payment_status}>
                                <select
                                    value={form.data.payment_status}
                                    onChange={(e) => form.setData('payment_status', e.target.value as PaymentStatus)}
                                    className={selectClass}
                                >
                                    {paymentStatuses.map((status) => (
                                        <option key={status} value={status}>
                                            {capitalize(status.replace(/_/g, ' '))}
                                        </option>
                                    ))}
                                </select>
                            </FormField>
                            <FormField
                                label="Internal notes"
                                error={form.errors.notes}
                                hint="Visible only to store staff."
                            >
                                <textarea
                                    value={form.data.notes}
                                    onChange={(e) => form.setData('notes', e.target.value)}
                                    className={`${inputClass} min-h-28 resize-y`}
                                    placeholder="Fulfilment notes, tracking info, coupon details..."
                                />
                            </FormField>
                            <button type="submit" disabled={form.processing} className={`${primaryButtonClass} w-full`}>
                                {form.processing ? 'Saving...' : 'Save changes'}
                            </button>
                        </div>
                    </form>

                    <section className={`${cardClass} p-6`}>
                        <h2 className="font-serif text-xl tracking-tight">Order summary</h2>
                        <dl className="mt-4 space-y-3 text-sm">
                            <div className="flex justify-between gap-4">
                                <dt className="text-[var(--color-muted)]">Order number</dt>
                                <dd className="font-medium">{order.number}</dd>
                            </div>
                            <div className="flex justify-between gap-4">
                                <dt className="text-[var(--color-muted)]">Order ID</dt>
                                <dd>#{order.id}</dd>
                            </div>
                            <div className="flex justify-between gap-4">
                                <dt className="text-[var(--color-muted)]">Placed</dt>
                                <dd>{formatDate(order.created_at)}</dd>
                            </div>
                            <div className="flex justify-between gap-4">
                                <dt className="text-[var(--color-muted)]">Total</dt>
                                <dd className="font-medium">{formatMoney(order.total_cents, currency)}</dd>
                            </div>
                        </dl>
                    </section>
                </div>
            </div>
        </AdminLayout>
    );
}
