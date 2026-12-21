import { Head, Link, router } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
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
                            : 'border border-[var(--color-line)] bg-white text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                    }`}
                >
                    All
                    <span
                        className={`rounded-full px-1.5 py-0.5 text-[10px] ${!filters.status ? 'bg-white/20 text-white' : 'bg-[#f3efe8] text-[var(--color-muted)]'}`}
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
                                : 'border border-[var(--color-line)] bg-white text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                        }`}
                    >
                        {status}
                        <span
                            className={`rounded-full px-1.5 py-0.5 text-[10px] ${filters.status === status ? 'bg-white/20 text-white' : 'bg-[#f3efe8] text-[var(--color-muted)]'}`}
                        >
                            {statusCounts[status] ?? 0}
                        </span>
                    </button>
                ))}
            </div>

            <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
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

                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-[#faf8f4] text-[var(--color-muted)]">
                            <tr>
                                <th className="px-6 py-3 font-medium">Order</th>
                                <th className="px-4 py-3 font-medium">Customer</th>
                                <th className="px-4 py-3 font-medium">Total</th>
                                <th className="px-4 py-3 font-medium">Payment</th>
                                <th className="px-4 py-3 font-medium">Status</th>
                                <th className="px-6 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {orders.data.length === 0 ? (
                                <tr>
                                    <td colSpan={6} className="px-6 py-14 text-center">
                                        <p className="font-serif text-2xl tracking-tight">No orders found</p>
                                        <p className="mt-2 text-sm text-[var(--color-muted)]">
                                            {filters.q || filters.status || filters.payment_status
                                                ? 'Try changing your search or filters.'
                                                : 'Completed checkouts will appear here.'}
                                        </p>
                                    </td>
                                </tr>
                            ) : (
                                orders.data.map((order) => (
                                    <tr key={order.id} className="border-t border-[var(--color-line)]">
                                        <td className="px-6 py-4">
                                            <Link
                                                href={`/admin/orders/${order.id}`}
                                                className="font-medium text-[var(--color-ink)] underline underline-offset-4 hover:text-[var(--color-moss)]"
                                            >
                                                {order.number}
                                            </Link>
                                            <p className="mt-1 text-xs text-[var(--color-muted)]">
                                                {formatDate(order.created_at)}
                                            </p>
                                        </td>
                                        <td className="px-4 py-4">
                                            <p className="text-[var(--color-ink)]">{order.customer_name}</p>
                                            <p className="mt-0.5 text-xs text-[var(--color-muted)]">
                                                {order.customer_email}
                                            </p>
                                        </td>
                                        <td className="px-4 py-4 font-medium text-[var(--color-ink)]">
                                            {formatMoney(order.total_cents, order.currency ?? 'USD')}
                                        </td>
                                        <td className="px-4 py-4">
                                            <StatusBadge tone={paymentStatusTone(order.payment_status)}>
                                                {order.payment_status}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-4 py-4">
                                            <StatusBadge tone={orderStatusTone(order.status)}>
                                                {capitalize(order.status)}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-6 py-4 text-right">
                                            <Link
                                                href={`/admin/orders/${order.id}`}
                                                className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                                            >
                                                <span className="inline-flex items-center gap-1">
                                                    View order <ArrowRight size={13} strokeWidth={1.8} />
                                                </span>
                                            </Link>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>

                <Pagination paginator={orders} />
            </div>
        </AdminLayout>
    );
}
