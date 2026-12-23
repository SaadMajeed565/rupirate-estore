import { useForm } from '@inertiajs/react';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass, selectClass } from './admin/FormField';
import { formatDate } from '../lib/date';
import { formatMoney } from '../lib/money';
import type { Order, OrderItem, SalesWorkspace } from '../types';

function label(value: string): string {
    return value.replace(/_/g, ' ').replace(/\b\w/g, (c) => c.toUpperCase());
}

function Section({ title, id, children }: { title: string; id?: string; children: React.ReactNode }) {
    return (
        <section id={id} className={`${cardClass} scroll-mt-36 p-6`}>
            <h2 className="font-serif text-xl tracking-tight">{title}</h2>
            <div className="mt-4 space-y-4 text-sm">{children}</div>
        </section>
    );
}

function Empty({ children }: { children: React.ReactNode }) {
    return <p className="text-[var(--color-muted)]">{children}</p>;
}

function QuantityRows({
    items,
    values,
    onChange,
}: {
    items: OrderItem[];
    values: { order_item_id: number; quantity: number }[];
    onChange: (values: { order_item_id: number; quantity: number }[]) => void;
}) {
    return (
        <div className="space-y-2">
            {items.map((item, index) => (
                <div key={item.id} className="flex items-center justify-between gap-3">
                    <span className="min-w-0">
                        {item.product_name}
                        {item.variant_name ? ` — ${item.variant_name}` : ''}{' '}
                        <span className="text-[var(--color-muted)]">(ordered {item.quantity})</span>
                    </span>
                    <input
                        type="number"
                        min={0}
                        max={item.quantity}
                        value={values[index]?.quantity ?? 0}
                        onChange={(e) => {
                            const next = [...values];
                            next[index] = { order_item_id: item.id, quantity: Number(e.target.value) || 0 };
                            onChange(next);
                        }}
                        className="w-20 rounded-[2px] border border-[var(--color-line)] px-2 py-1.5 text-right"
                    />
                </div>
            ))}
        </div>
    );
}

function zeroQuantities(items: OrderItem[]) {
    return items.map((item) => ({ order_item_id: item.id, quantity: 0 }));
}

export function AdminSalesWorkspace({
    order,
    items,
    workspace,
}: {
    order: Order;
    items: OrderItem[];
    workspace: SalesWorkspace;
}) {
    const currency = order.currency ?? 'USD';
    const invoiceForm = useForm({ send_email: true });
    const shipmentForm = useForm({
        carrier: '',
        tracking_number: '',
        notes: '',
        mark_shipped: true,
        items: zeroQuantities(items),
    });
    const refundForm = useForm({
        items: zeroQuantities(items),
        shipping_cents: 0,
        tax_cents: 0,
        reason: '',
        restock: false,
        inventory_source_id: (workspace.inventorySources[0]?.id ?? null) as number | null,
    });
    const commentForm = useForm({ comment: '', customer_visible: false });

    return (
        <div className="space-y-6">
            <Section id="invoices" title="Invoices">
                {workspace.invoices.length === 0 ? (
                    <Empty>
                        No invoice yet. Paid orders are invoiced automatically; create one now for offline payment.
                    </Empty>
                ) : (
                    workspace.invoices.map((invoice) => (
                        <div key={invoice.id} className="flex flex-wrap items-center justify-between gap-3">
                            <div>
                                <p className="font-medium">
                                    {invoice.number} · {label(invoice.status)}
                                </p>
                                <p className="text-[var(--color-muted)]">
                                    Total {formatMoney(invoice.total_cents, invoice.currency)} · Paid{' '}
                                    {formatMoney(invoice.paid_cents, invoice.currency)} · Refunded{' '}
                                    {formatMoney(invoice.refunded_cents, invoice.currency)}
                                    {invoice.emailed_at ? ` · Emailed ${formatDate(invoice.emailed_at)}` : ''}
                                </p>
                            </div>
                            <div className="flex gap-2">
                                <a
                                    className={secondaryButtonClass}
                                    href={`/admin/orders/${order.id}/invoices/${invoice.id}`}
                                >
                                    View
                                </a>
                                <a
                                    className={secondaryButtonClass}
                                    href={`/admin/orders/${order.id}/invoices/${invoice.id}/pdf`}
                                >
                                    PDF
                                </a>
                            </div>
                        </div>
                    ))
                )}
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        invoiceForm.post(`/admin/orders/${order.id}/invoices`, { preserveScroll: true });
                    }}
                    className="flex flex-wrap items-center gap-3"
                >
                    <label className="flex items-center gap-2">
                        <input
                            type="checkbox"
                            checked={invoiceForm.data.send_email}
                            onChange={(e) => invoiceForm.setData('send_email', e.target.checked)}
                        />
                        Email customer
                    </label>
                    <button className={primaryButtonClass} disabled={invoiceForm.processing}>
                        {workspace.invoices.length ? 'Resend / ensure invoice' : 'Create invoice'}
                    </button>
                </form>
            </Section>

            <Section id="shipments" title="Shipments">
                {workspace.shipments.length === 0 && <Empty>No shipments yet.</Empty>}
                {workspace.shipments.map((shipment) => (
                    <ShipmentRow
                        key={shipment.id}
                        order={order}
                        items={items}
                        workspace={workspace}
                        shipmentId={shipment.id}
                    />
                ))}
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        shipmentForm.post(`/admin/orders/${order.id}/shipments`, { preserveScroll: true });
                    }}
                    className="space-y-3 border-t border-[var(--color-line)] pt-4"
                >
                    <p className="font-medium">New shipment</p>
                    <QuantityRows
                        items={items}
                        values={shipmentForm.data.items}
                        onChange={(values) => shipmentForm.setData('items', values)}
                    />
                    <div className="grid gap-3 sm:grid-cols-2">
                        <input
                            className={inputClass}
                            placeholder="Carrier"
                            value={shipmentForm.data.carrier}
                            onChange={(e) => shipmentForm.setData('carrier', e.target.value)}
                        />
                        <input
                            className={inputClass}
                            placeholder="Tracking number"
                            value={shipmentForm.data.tracking_number}
                            onChange={(e) => shipmentForm.setData('tracking_number', e.target.value)}
                        />
                    </div>
                    <label className="flex items-center gap-2">
                        <input
                            type="checkbox"
                            checked={shipmentForm.data.mark_shipped}
                            onChange={(e) => shipmentForm.setData('mark_shipped', e.target.checked)}
                        />
                        Mark shipped now (deducts stock once, emails tracking)
                    </label>
                    {shipmentForm.errors.items && <p className="text-danger">{shipmentForm.errors.items}</p>}
                    <button className={primaryButtonClass} disabled={shipmentForm.processing}>
                        Create shipment
                    </button>
                </form>
            </Section>

            <Section id="refunds" title="Refunds">
                {workspace.refunds.length === 0 && <Empty>No refunds yet.</Empty>}
                {workspace.refunds.map((refund) => (
                    <div key={refund.id} className="flex flex-wrap justify-between gap-2">
                        <span>
                            <strong>{refund.number}</strong> · {label(refund.status)}
                            {refund.gateway_status ? ` · ${refund.gateway_status}` : ''}
                            {refund.restocked ? ' · restocked' : ''}
                        </span>
                        <span>{formatMoney(refund.amount_cents, refund.currency)}</span>
                    </div>
                ))}
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        refundForm.post(`/admin/orders/${order.id}/refunds`, { preserveScroll: true });
                    }}
                    className="space-y-3 border-t border-[var(--color-line)] pt-4"
                >
                    <p className="font-medium">New refund</p>
                    <QuantityRows
                        items={items}
                        values={refundForm.data.items}
                        onChange={(values) => refundForm.setData('items', values)}
                    />
                    <div className="grid gap-3 sm:grid-cols-2">
                        <label>
                            Shipping refund (cents)
                            <input
                                type="number"
                                min={0}
                                className={inputClass}
                                value={refundForm.data.shipping_cents}
                                onChange={(e) => refundForm.setData('shipping_cents', Number(e.target.value) || 0)}
                            />
                        </label>
                        <label>
                            Tax refund (cents)
                            <input
                                type="number"
                                min={0}
                                className={inputClass}
                                value={refundForm.data.tax_cents}
                                onChange={(e) => refundForm.setData('tax_cents', Number(e.target.value) || 0)}
                            />
                        </label>
                    </div>
                    <input
                        className={inputClass}
                        placeholder="Reason"
                        value={refundForm.data.reason}
                        onChange={(e) => refundForm.setData('reason', e.target.value)}
                    />
                    <div className="flex flex-wrap items-center gap-3">
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={refundForm.data.restock}
                                onChange={(e) => refundForm.setData('restock', e.target.checked)}
                            />
                            Restock into
                        </label>
                        <select
                            className={selectClass}
                            value={refundForm.data.inventory_source_id ?? ''}
                            onChange={(e) =>
                                refundForm.setData(
                                    'inventory_source_id',
                                    e.target.value ? Number(e.target.value) : null,
                                )
                            }
                        >
                            {workspace.inventorySources.map((source) => (
                                <option key={source.id} value={source.id}>
                                    {source.name}
                                </option>
                            ))}
                        </select>
                    </div>
                    {refundForm.errors.items && <p className="text-danger">{refundForm.errors.items}</p>}
                    <button className={primaryButtonClass} disabled={refundForm.processing}>
                        Issue refund
                    </button>
                </form>
            </Section>

            <Section id="returns" title="Returns (RMA)">
                {workspace.returns.length === 0 && <Empty>No return requests.</Empty>}
                {workspace.returns.map((request) => (
                    <ReturnRow
                        key={request.id}
                        order={order}
                        items={items}
                        workspace={workspace}
                        returnId={request.id}
                    />
                ))}
            </Section>

            <Section id="transactions" title="Transactions">
                {workspace.transactions.length === 0 && <Empty>No payment transactions recorded.</Empty>}
                {workspace.transactions.map((row) => (
                    <div key={row.id} className="flex flex-wrap justify-between gap-2">
                        <span>
                            {label(row.kind)} · {row.method_title ?? row.gateway ?? '—'} · {label(row.status)}
                            {row.gateway_id ? <span className="font-mono text-xs"> · {row.gateway_id}</span> : null}
                        </span>
                        <span>
                            {formatMoney(row.amount_cents, row.currency)} · {formatDate(row.created_at)}
                        </span>
                    </div>
                ))}
            </Section>

            <Section id="history" title="History & comments">
                <HistoryList workspace={workspace} />
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        commentForm.post(`/admin/orders/${order.id}/comments`, {
                            preserveScroll: true,
                            onSuccess: () => commentForm.reset('comment'),
                        });
                    }}
                    className="space-y-3 border-t border-[var(--color-line)] pt-4"
                >
                    <textarea
                        className={`${inputClass} min-h-20`}
                        placeholder="Add a comment…"
                        value={commentForm.data.comment}
                        onChange={(e) => commentForm.setData('comment', e.target.value)}
                    />
                    <div className="flex flex-wrap items-center gap-3">
                        <label className="flex items-center gap-2">
                            <input
                                type="checkbox"
                                checked={commentForm.data.customer_visible}
                                onChange={(e) => commentForm.setData('customer_visible', e.target.checked)}
                            />
                            Visible to customer
                        </label>
                        <button className={primaryButtonClass} disabled={commentForm.processing}>
                            Add comment
                        </button>
                    </div>
                </form>
            </Section>
            <span className="hidden">{currency}</span>
        </div>
    );
}

function ShipmentRow({
    order,
    items,
    workspace,
    shipmentId,
}: {
    order: Order;
    items: OrderItem[];
    workspace: SalesWorkspace;
    shipmentId: number;
}) {
    const shipment = workspace.shipments.find((row) => row.id === shipmentId)!;
    const lines = workspace.shipmentItems.filter((row) => row.shipment_id === shipmentId);
    const form = useForm({
        status: shipment.status === 'pending' ? 'shipped' : 'delivered',
        carrier: shipment.carrier ?? '',
        tracking_number: shipment.tracking_number ?? '',
    });
    return (
        <div className="border-b border-[var(--color-line)] pb-3">
            <p>
                <strong>{shipment.number}</strong> · {label(shipment.status)}
                {shipment.carrier ? ` · ${shipment.carrier}` : ''}
                {shipment.tracking_number ? ` · ${shipment.tracking_number}` : ''}
            </p>
            <p className="text-[var(--color-muted)]">
                {lines
                    .map((line) => {
                        const item = items.find((row) => row.id === line.order_item_id);
                        return `${item?.product_name ?? 'Item'} × ${line.quantity}`;
                    })
                    .join(', ')}
            </p>
            {(shipment.status === 'pending' || shipment.status === 'shipped') && (
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post(`/admin/orders/${order.id}/shipments/${shipment.id}`, { preserveScroll: true });
                    }}
                    className="mt-2 flex flex-wrap gap-2"
                >
                    <select
                        className={selectClass}
                        value={form.data.status}
                        onChange={(e) => form.setData('status', e.target.value)}
                    >
                        {shipment.status === 'pending' && (
                            <>
                                <option value="shipped">Mark shipped</option>
                                <option value="cancelled">Cancel shipment</option>
                            </>
                        )}
                        {shipment.status === 'shipped' && <option value="delivered">Mark delivered</option>}
                    </select>
                    <input
                        className={inputClass}
                        placeholder="Carrier"
                        value={form.data.carrier}
                        onChange={(e) => form.setData('carrier', e.target.value)}
                    />
                    <input
                        className={inputClass}
                        placeholder="Tracking"
                        value={form.data.tracking_number}
                        onChange={(e) => form.setData('tracking_number', e.target.value)}
                    />
                    <button className={secondaryButtonClass} disabled={form.processing}>
                        Update
                    </button>
                    {form.errors.status && <p className="w-full text-danger">{form.errors.status}</p>}
                </form>
            )}
        </div>
    );
}

function ReturnRow({
    order,
    items,
    workspace,
    returnId,
}: {
    order: Order;
    items: OrderItem[];
    workspace: SalesWorkspace;
    returnId: number;
}) {
    const request = workspace.returns.find((row) => row.id === returnId)!;
    const lines = workspace.returnItems.filter((row) => row.return_request_id === returnId);
    const form = useForm({
        status: 'approved',
        admin_note: request.admin_note ?? '',
        restock: true,
        inventory_source_id: (workspace.inventorySources[0]?.id ?? null) as number | null,
        refund_shipping_cents: 0,
        refund_tax_cents: 0,
    });
    return (
        <div className="border-b border-[var(--color-line)] pb-3">
            <p>
                <strong>{request.number}</strong> · {label(request.status)}
                {request.restocked ? ' · restocked' : ''}
            </p>
            <p className="text-[var(--color-muted)]">
                {lines
                    .map((line) => {
                        const item = items.find((row) => row.id === line.order_item_id);
                        return `${item?.product_name ?? 'Item'} × ${line.quantity}`;
                    })
                    .join(', ')}{' '}
                — {request.reason}
            </p>
            {request.status !== 'closed' && (
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        form.post(`/admin/orders/${order.id}/returns/${request.id}`, { preserveScroll: true });
                    }}
                    className="mt-2 flex flex-wrap items-center gap-2"
                >
                    <select
                        className={selectClass}
                        value={form.data.status}
                        onChange={(e) => form.setData('status', e.target.value)}
                    >
                        <option value="approved">Approve</option>
                        <option value="rejected">Reject</option>
                        <option value="received">Mark received</option>
                        <option value="refunded">Refund return</option>
                        <option value="closed">Close</option>
                    </select>
                    <label className="flex items-center gap-2">
                        <input
                            type="checkbox"
                            checked={form.data.restock}
                            onChange={(e) => form.setData('restock', e.target.checked)}
                        />
                        Restock
                    </label>
                    <select
                        className={selectClass}
                        value={form.data.inventory_source_id ?? ''}
                        onChange={(e) =>
                            form.setData('inventory_source_id', e.target.value ? Number(e.target.value) : null)
                        }
                    >
                        {workspace.inventorySources.map((source) => (
                            <option key={source.id} value={source.id}>
                                {source.name}
                            </option>
                        ))}
                    </select>
                    <input
                        className={inputClass}
                        placeholder="Admin note"
                        value={form.data.admin_note}
                        onChange={(e) => form.setData('admin_note', e.target.value)}
                    />
                    <button className={secondaryButtonClass} disabled={form.processing}>
                        Update return
                    </button>
                    {form.errors.status && <p className="w-full text-danger">{form.errors.status}</p>}
                </form>
            )}
        </div>
    );
}

function HistoryList({ workspace }: { workspace: SalesWorkspace }) {
    if (workspace.history.length === 0) return <Empty>No history yet.</Empty>;
    return (
        <ol className="space-y-3">
            {workspace.history.map((row) => (
                <li key={row.id} className="flex gap-3">
                    <span className="mt-1.5 h-2 w-2 shrink-0 rounded-full bg-[var(--color-moss)]" />
                    <div>
                        <p>{row.comment ?? label(row.kind)}</p>
                        <p className="text-xs text-[var(--color-muted)]">
                            {formatDate(row.created_at)}
                            {row.status ? ` · ${label(row.status)}` : ''}
                            {row.payment_status ? ` · payment ${label(row.payment_status)}` : ''}
                            {!row.customer_visible ? ' · internal' : ''}
                        </p>
                    </div>
                </li>
            ))}
        </ol>
    );
}

export function CustomerSalesWorkspace({
    order,
    items,
    workspace,
}: {
    order: Order;
    items: OrderItem[];
    workspace: SalesWorkspace;
}) {
    const returnForm = useForm({ reason: '', items: zeroQuantities(items) });
    return (
        <div className="space-y-6">
            <Section title="Invoices">
                {workspace.invoices.length === 0 && (
                    <Empty>Your invoice will appear here once payment is confirmed.</Empty>
                )}
                {workspace.invoices.map((invoice) => (
                    <div key={invoice.id} className="flex flex-wrap items-center justify-between gap-3">
                        <span>
                            <strong>{invoice.number}</strong> · {label(invoice.status)} ·{' '}
                            {formatMoney(invoice.total_cents, invoice.currency)}
                        </span>
                        <span className="flex gap-2">
                            <a
                                className={secondaryButtonClass}
                                href={`/account/orders/${order.id}/invoices/${invoice.id}`}
                            >
                                View
                            </a>
                            <a
                                className={secondaryButtonClass}
                                href={`/account/orders/${order.id}/invoices/${invoice.id}/pdf`}
                            >
                                PDF
                            </a>
                        </span>
                    </div>
                ))}
            </Section>

            <Section title="Shipments & tracking">
                {workspace.shipments.length === 0 && <Empty>Nothing has shipped yet.</Empty>}
                {workspace.shipments.map((shipment) => (
                    <div key={shipment.id}>
                        <p>
                            <strong>{shipment.number}</strong> · {label(shipment.status)}
                            {shipment.carrier ? ` · ${shipment.carrier}` : ''}
                            {shipment.tracking_number ? ` · Tracking ${shipment.tracking_number}` : ''}
                        </p>
                        <p className="text-[var(--color-muted)]">
                            {workspace.shipmentItems
                                .filter((line) => line.shipment_id === shipment.id)
                                .map((line) => {
                                    const item = items.find((row) => row.id === line.order_item_id);
                                    return `${item?.product_name ?? 'Item'} × ${line.quantity}`;
                                })
                                .join(', ')}
                        </p>
                    </div>
                ))}
            </Section>

            {workspace.refunds.length > 0 && (
                <Section title="Refunds">
                    {workspace.refunds.map((refund) => (
                        <div key={refund.id} className="flex justify-between gap-2">
                            <span>
                                {refund.number} · {label(refund.status)}
                            </span>
                            <span>{formatMoney(refund.amount_cents, refund.currency)}</span>
                        </div>
                    ))}
                </Section>
            )}

            <Section title="Returns">
                {workspace.returns.map((request) => (
                    <p key={request.id}>
                        <strong>{request.number}</strong> · {label(request.status)} — {request.reason}
                        {request.admin_note ? (
                            <span className="text-[var(--color-muted)]"> · {request.admin_note}</span>
                        ) : null}
                    </p>
                ))}
                <form
                    onSubmit={(e) => {
                        e.preventDefault();
                        returnForm.post(`/account/orders/${order.id}/returns`, { preserveScroll: true });
                    }}
                    className="space-y-3 border-t border-[var(--color-line)] pt-4"
                >
                    <p className="font-medium">Request a return</p>
                    <QuantityRows
                        items={items}
                        values={returnForm.data.items}
                        onChange={(values) => returnForm.setData('items', values)}
                    />
                    <textarea
                        className={`${inputClass} min-h-20`}
                        placeholder="Why are you returning these items?"
                        value={returnForm.data.reason}
                        onChange={(e) => returnForm.setData('reason', e.target.value)}
                    />
                    {returnForm.errors.items && <p className="text-danger">{returnForm.errors.items}</p>}
                    {returnForm.errors.reason && <p className="text-danger">{returnForm.errors.reason}</p>}
                    <button className={primaryButtonClass} disabled={returnForm.processing}>
                        Request return
                    </button>
                </form>
            </Section>

            <Section title="Order history">
                <HistoryList workspace={workspace} />
            </Section>
        </div>
    );
}
