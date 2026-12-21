import { Head, Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDateShort } from '../../../lib/date';
import { formatMoney } from '../../../lib/money';
import type { Coupon, Paginator } from '../../../types';

type Filters = { q: string; status: string; sort: string };
type Props = { coupons: Paginator<Coupon>; filters: Filters };

export default function AdminCoupons({ coupons, filters }: Props) {
    const [q, setQ] = useState(filters.q ?? '');

    function navigate(overrides: { q?: string; status?: string; sort?: string }) {
        const next = {
            q: overrides.q ?? q,
            status: overrides.status ?? filters.status ?? '',
            sort: overrides.sort ?? filters.sort ?? 'newest',
        };
        const params: Record<string, string> = {};
        if (next.q.trim()) params.q = next.q.trim();
        if (next.status) params.status = next.status;
        if (next.sort && next.sort !== 'newest') params.sort = next.sort;
        router.get('/admin/coupons', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    return (
        <AdminLayout
            title="Coupons"
            active="coupons"
            actions={
                <Link href="/admin/coupons/create" className={primaryButtonClass}>
                    <span className="inline-flex items-center gap-1.5">
                        <Plus size={15} strokeWidth={1.9} />
                        New coupon
                    </span>
                </Link>
            }
        >
            <Head title="Admin Coupons" />

            <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                        <form onSubmit={submitSearch} className="flex w-full max-w-md gap-2">
                            <input
                                value={q}
                                onChange={(e) => setQ(e.target.value)}
                                placeholder="Search coupon codes..."
                                className={`${inputClass} py-2.5`}
                            />
                            <button className="rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white">
                                Search
                            </button>
                        </form>
                        <div className="flex flex-wrap items-center gap-2">
                            <select
                                value={filters.status ?? ''}
                                onChange={(e) => navigate({ status: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="">All statuses</option>
                                <option value="active">Active</option>
                                <option value="inactive">Inactive</option>
                            </select>
                            <select
                                value={filters.sort ?? 'newest'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="newest">Newest first</option>
                                <option value="oldest">Oldest first</option>
                                <option value="code">Code A–Z</option>
                                <option value="used">Most used</option>
                            </select>
                            {(filters.q || filters.status) && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setQ('');
                                        router.get(
                                            '/admin/coupons',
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
                                <th className="px-6 py-3 font-medium">Code</th>
                                <th className="px-4 py-3 font-medium">Discount</th>
                                <th className="px-4 py-3 font-medium">Minimum order</th>
                                <th className="px-4 py-3 font-medium">Usage</th>
                                <th className="px-4 py-3 font-medium">Status</th>
                                <th className="px-4 py-3 font-medium">Created</th>
                                <th className="px-6 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {coupons.data.length === 0 ? (
                                <tr>
                                    <td colSpan={7} className="px-6 py-14 text-center">
                                        <p className="font-serif text-2xl tracking-tight">No coupons found</p>
                                        <p className="mt-2 text-sm text-[var(--color-muted)]">
                                            {filters.q || filters.status
                                                ? 'Try changing your search or filters.'
                                                : 'Create a coupon code to offer discounts at checkout.'}
                                        </p>
                                        <Link href="/admin/coupons/create" className={`${primaryButtonClass} mt-5`}>
                                            <span className="inline-flex items-center gap-1.5">
                                                <Plus size={15} strokeWidth={1.9} />
                                                New coupon
                                            </span>
                                        </Link>
                                    </td>
                                </tr>
                            ) : (
                                coupons.data.map((coupon) => (
                                    <tr key={coupon.id} className="border-t border-[var(--color-line)]">
                                        <td className="px-6 py-4">
                                            <Link
                                                href={`/admin/coupons/${coupon.id}/edit`}
                                                className="font-mono font-medium tracking-wide text-[var(--color-ink)] underline-offset-4 hover:text-[var(--color-moss)] hover:underline"
                                            >
                                                {coupon.code}
                                            </Link>
                                        </td>
                                        <td className="px-4 py-4 text-[var(--color-ink)]">
                                            {coupon.kind === 'percent' ? `${coupon.value}%` : formatMoney(coupon.value)}
                                        </td>
                                        <td className="px-4 py-4 text-[var(--color-muted)]">
                                            {coupon.min_order_cents > 0 ? formatMoney(coupon.min_order_cents) : '—'}
                                        </td>
                                        <td className="px-4 py-4 text-[var(--color-muted)]">
                                            {coupon.used_count} / {coupon.usage_limit ?? '∞'}
                                        </td>
                                        <td className="px-4 py-4">
                                            <StatusBadge tone={coupon.is_active ? 'moss' : 'slate'}>
                                                {coupon.is_active ? 'Active' : 'Inactive'}
                                            </StatusBadge>
                                        </td>
                                        <td className="px-4 py-4 text-xs text-[var(--color-muted)]">
                                            {formatDateShort(coupon.created_at)}
                                        </td>
                                        <td className="px-6 py-4">
                                            <div className="flex items-center justify-end gap-3 text-xs">
                                                <Link
                                                    href={`/admin/coupons/${coupon.id}/edit`}
                                                    className="font-medium text-[var(--color-moss)] hover:underline"
                                                >
                                                    Edit
                                                </Link>
                                                <button
                                                    type="button"
                                                    onClick={() => {
                                                        if (confirm(`Delete coupon "${coupon.code}"?`)) {
                                                            router.delete(`/admin/coupons/${coupon.id}`, {
                                                                preserveScroll: true,
                                                            });
                                                        }
                                                    }}
                                                    className="text-[#b45443] hover:underline"
                                                >
                                                    Delete
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>

                <Pagination paginator={coupons} />
            </div>
        </AdminLayout>
    );
}
