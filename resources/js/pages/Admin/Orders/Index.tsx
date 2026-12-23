import { Head, Link, router } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import DataGrid from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, secondaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDate } from '../../../lib/date';
import { formatMoney } from '../../../lib/money';
import type { Order, Paginator } from '../../../types';
import { orderStatusTone, paymentStatusTone } from '../../../lib/status';

type Filters = { q: string; status: string; payment_status: string; sort: string };
type Props = {
    orders: Paginator<Order>;
    statusCounts: Record<string, number>;
    exportUrl: string;
    filters: Filters;
};

function capitalize(value: string): string {
    return value.charAt(0).toUpperCase() + value.slice(1);
}

const statuses = ['pending', 'processing', 'shipped', 'delivered', 'cancelled'];

export default function AdminOrders({ orders, statusCounts, exportUrl, filters }: Props) {
    const [q, setQ] = useState(filters.q ?? '');

    function navigate(overrides: { q?: string; status?: string; payment_status?: string; sort?: string }) {
        const next = {
            q: overrides.q ?? q,
            status: overrides.status ?? filters.status ?? '',
            payment_status: overrides.payment_status ?? filters.payment_status ?? '',
            sort: overrides.sort ?? filters.sort ?? 'newest',
        };
        const params: Record<string, string> = {};
        if (next.q.trim()) params.q = next.q.trim();
        if (next.status) params.status = next.status;
        if (next.payment_status) params.payment_status = next.payment_status;
        if (next.sort && next.sort !== 'newest') params.sort = next.sort;
        router.get('/admin/orders', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    return (
        <AdminLayout
            title="Orders"
            active="orders"
            actions={
                <a href={exportUrl} className={secondaryButtonClass}>
                    Export CSV
                </a>
            }
        >
            <Head title="Admin Orders" />

            <div className="mb-5 flex flex-wrap gap-2">
                <button
                    type="button"
                    onClick={() => navigate({ status: '' })}
                    className={`inline-flex items-center gap-2 rounded-full px-4 py-2 text-sm transition ${
                        !filters.status
                            ? 'bg-[var(--color-ink)] text-white'
                            : 'border border-[var(--color-line)] bg-surface text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                    }`}
                >
                    All
                    <span
                        className={`rounded-full px-1.5 py-0.5 text-[10px] ${!filters.status ? 'bg-surface/20 text-white' : 'bg-sand text-[var(--color-muted)]'}`}
                    >
                        {statusCounts.all ?? 0}
                    </span>
                </button>
                {statuses.map((status) => (
                    <button
                        key={status}
                        type="button"
                        onClick={() => navigate({ status })}
                        className={`inline-flex items-center gap-2 rounded-full px-4 py-2 text-sm capitalize transition ${
                            filters.status === status
                                ? 'bg-[var(--color-ink)] text-white'
                                : 'border border-[var(--color-line)] bg-surface text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                        }`}
                    >
                        {status}
                        <span
                            className={`rounded-full px-1.5 py-0.5 text-[10px] ${filters.status === status ? 'bg-surface/20 text-white' : 'bg-sand text-[var(--color-muted)]'}`}
                        >
                            {statusCounts[status] ?? 0}
                        </span>
                    </button>
                ))}
            </div>

            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                        <form onSubmit={submitSearch} className="flex w-full max-w-md gap-2">
                            <input
                                value={q}
                                onChange={(e) => setQ(e.target.value)}
                                placeholder="Search order #, customer, or email..."
                                className={`${inputClass} py-2.5`}
                            />
                            <button className="rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white">
                                Search
                            </button>
                        </form>
                        <div className="flex flex-wrap items-center gap-2">
                            <select
                                value={filters.payment_status ?? ''}
                                onChange={(e) => navigate({ payment_status: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="">All payments</option>
                                <option value="unpaid">Unpaid</option>
                                <option value="paid">Paid</option>
                                <option value="refunded">Refunded</option>
                                <option value="failed">Failed</option>
                            </select>
                            <select
                                value={filters.sort ?? 'newest'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="newest">Newest first</option>
                                <option value="oldest">Oldest first</option>
                                <option value="total_desc">Total: high to low</option>
                                <option value="total_asc">Total: low to high</option>
                            </select>
                            {(filters.q || filters.status || filters.payment_status) && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setQ('');
                                        router.get(
                                            '/admin/orders',
                                            {},
                                            { preserveState: true, preserveScroll: true, replace: true },
                                        );
                                    }}
                                    className="rounded-full px-3 py-2 text-xs text-[var(--color-muted)] underline underline-offset-4 hover:text-[var(--color-ink)]"
                                >
                                    Reset
                                </button>
                            )}
                        </div>
                    </div>
                </div>

                <DataGrid
                    id="admin-orders"
                    rows={orders.data}
                    rowId={(order) => order.id}
                    emptyTitle="No orders found"
                    emptyHint={
                        filters.q || filters.status || filters.payment_status
                            ? 'Try changing your search or filters.'
                            : 'Completed checkouts will appear here.'
                    }
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) => {
                                window.location.href = `/admin/orders/bulk-export?ids=${ids.join(',')}`;
                            },
                        },
                    ]}
                    columns={[
                        {
                            key: 'order',
                            label: 'Order',
                            sortValue: (o) => o.number,
                            render: (o) => (
                                <>
                                    <Link
                                        href={`/admin/orders/${o.id}`}
                                        className="font-medium text-[var(--color-ink)] underline underline-offset-4 hover:text-[var(--color-moss)]"
                                    >
                                        {o.number}
                                    </Link>
                                    <p className="mt-1 text-xs text-[var(--color-muted)]">{formatDate(o.created_at)}</p>
                                </>
                            ),
                        },
                        {
                            key: 'customer',
                            label: 'Customer',
                            sortValue: (o) => o.customer_name,
                            render: (o) => (
                                <>
                                    <p className="text-[var(--color-ink)]">{o.customer_name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{o.customer_email}</p>
                                </>
                            ),
                        },
                        {
                            key: 'total',
                            label: 'Total',
                            sortValue: (o) => o.total_cents,
                            render: (o) => (
                                <span className="font-medium text-[var(--color-ink)]">
                                    {formatMoney(o.total_cents, o.currency ?? 'USD')}
                                </span>
                            ),
                        },
                        {
                            key: 'payment',
                            label: 'Payment',
                            sortValue: (o) => o.payment_status,
                            render: (o) => (
                                <StatusBadge tone={paymentStatusTone(o.payment_status)}>{o.payment_status}</StatusBadge>
                            ),
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (o) => o.status,
                            render: (o) => (
                                <StatusBadge tone={orderStatusTone(o.status)}>{capitalize(o.status)}</StatusBadge>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (o) => (
                                <Link
                                    href={`/admin/orders/${o.id}`}
                                    className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                                >
                                    <span className="inline-flex items-center gap-1">
                                        View order <ArrowRight size={13} strokeWidth={1.8} />
                                    </span>
                                </Link>
                            ),
                        },
                    ]}
                />

                <Pagination paginator={orders} />
            </div>
        </AdminLayout>
    );
}
