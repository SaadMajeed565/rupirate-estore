import { Head, Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, primaryButtonClass, filterSelectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { promotionsTabs } from '../../../components/admin/hubs';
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
        router.get(
            '/admin/promotions',
            { tab: 'coupons', ...params },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/coupons', { action, ids }, { preserveScroll: true });

    return (
        <AdminLayout
            title="Promotions & pricing"
            active="promotions"
            actions={
                <Link href="/admin/coupons/create" className={primaryButtonClass}>
                    <span className="inline-flex items-center gap-1.5">
                        <Plus size={15} strokeWidth={1.9} />
                        New coupon
                    </span>
                </Link>
            }
        >
            <AdminTabs tabs={promotionsTabs} active="coupons" label="Promotions & pricing" />
            <Head title="Admin Coupons" />

            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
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
                                className={`${filterSelectClass}`}
                            >
                                <option value="">All statuses</option>
                                <option value="active">Active</option>
                                <option value="inactive">Inactive</option>
                            </select>
                            <select
                                value={filters.sort ?? 'newest'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${filterSelectClass}`}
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
                                            '/admin/promotions',
                                            { tab: 'coupons' },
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
                    id="admin-coupons"
                    rows={coupons.data}
                    rowId={(coupon) => coupon.id}
                    emptyTitle="No coupons found"
                    emptyHint={
                        filters.q || filters.status
                            ? 'Try changing your search or filters.'
                            : 'Create a coupon code to offer discounts at checkout.'
                    }
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'coupons.csv',
                                    coupons.data.filter((c) => ids.includes(c.id)),
                                    [
                                        { label: 'Code', value: (c) => c.code },
                                        {
                                            label: 'Discount',
                                            value: (c) => (c.kind === 'percent' ? `${c.value}%` : formatMoney(c.value)),
                                        },
                                        {
                                            label: 'Minimum order',
                                            value: (c) => (c.min_order_cents > 0 ? formatMoney(c.min_order_cents) : ''),
                                        },
                                        { label: 'Used', value: (c) => c.used_count },
                                        { label: 'Usage limit', value: (c) => c.usage_limit ?? '' },
                                        { label: 'Status', value: (c) => (c.is_active ? 'Active' : 'Inactive') },
                                        { label: 'Created', value: (c) => c.created_at ?? '' },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm: 'Delete {count} selected coupons? This cannot be undone.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'code',
                            label: 'Code',
                            sortValue: (c) => c.code,
                            render: (c) => (
                                <Link
                                    href={`/admin/coupons/${c.id}/edit`}
                                    className="font-mono font-medium tracking-wide text-[var(--color-ink)] underline-offset-4 hover:text-[var(--color-moss)] hover:underline"
                                >
                                    {c.code}
                                </Link>
                            ),
                        },
                        {
                            key: 'discount',
                            label: 'Discount',
                            hideOnMobile: true,
                            sortValue: (c) => c.value,
                            render: (c) => (
                                <span className="text-[var(--color-ink)]">
                                    {c.kind === 'percent' ? `${c.value}%` : formatMoney(c.value)}
                                </span>
                            ),
                        },
                        {
                            key: 'minimum',
                            label: 'Minimum order',
                            hideOnMobile: true,
                            sortValue: (c) => c.min_order_cents,
                            render: (c) => (
                                <span className="text-[var(--color-muted)]">
                                    {c.min_order_cents > 0 ? formatMoney(c.min_order_cents) : '—'}
                                </span>
                            ),
                        },
                        {
                            key: 'usage',
                            label: 'Usage',
                            hideOnMobile: true,
                            sortValue: (c) => c.used_count,
                            render: (c) => (
                                <span className="text-[var(--color-muted)]">
                                    {c.used_count} / {c.usage_limit ?? '∞'}
                                </span>
                            ),
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (c) => (c.is_active ? 'active' : 'inactive'),
                            render: (c) => (
                                <StatusBadge tone={c.is_active ? 'moss' : 'slate'}>
                                    {c.is_active ? 'Active' : 'Inactive'}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'created',
                            label: 'Created',
                            hideOnMobile: true,
                            sortValue: (c) => c.created_at ?? '',
                            render: (c) => (
                                <span className="text-xs text-[var(--color-muted)]">
                                    {formatDateShort(c.created_at)}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (c) => (
                                <div className="flex items-center justify-end gap-3 text-xs">
                                    <Link
                                        href={`/admin/coupons/${c.id}/edit`}
                                        className="font-medium text-[var(--color-moss)] hover:underline"
                                    >
                                        Edit
                                    </Link>
                                    <button
                                        type="button"
                                        onClick={() => {
                                            if (confirm(`Delete coupon "${c.code}"?`)) {
                                                router.delete(`/admin/coupons/${c.id}`, { preserveScroll: true });
                                            }
                                        }}
                                        className="text-danger hover:underline"
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {coupons.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <Link href="/admin/coupons/create" className={primaryButtonClass}>
                            <span className="inline-flex items-center gap-1.5">
                                <Plus size={15} strokeWidth={1.9} />
                                New coupon
                            </span>
                        </Link>
                    </div>
                )}

                <Pagination paginator={coupons} />
            </div>
        </AdminLayout>
    );
}
