import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { shippingTabs } from '../../../components/admin/hubs';
import { formatMoney } from '../../../lib/money';
import type { Paginator, ShippingMethod, ShippingZone } from '../../../types';

type Props = { methods: Paginator<ShippingMethod>; zones: ShippingZone[] };

export default function Index({ methods, zones }: Props) {
    const zoneName = (id?: number | null) => zones.find((z) => z.id === id)?.name ?? 'Everywhere';
    const amountLabel = (item: ShippingMethod) =>
        item.kind === 'free' ? 'Free' : item.kind === 'weight' ? 'By weight' : formatMoney(item.amount_cents);
    function destroy(item: ShippingMethod) {
        if (!confirm(`Delete shipping method "${item.title}"?`)) return;
        router.delete(`/admin/shipping/${item.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/shipping-methods', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Shipping" active="shipping">
            <AdminTabs tabs={shippingTabs} active="methods" label="Shipping" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Shipping methods</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Flat, free-over, weight, per-item and pickup rates, optionally limited to a zone.
                    </p>
                </div>
                <Link href="/admin/shipping/create" className={primaryButtonClass}>
                    New shipping method
                </Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-shipping-methods"
                    rows={methods.data}
                    rowId={(item) => item.id}
                    emptyTitle="Nothing here yet"
                    emptyHint="Add a flat, free-over, weight, per-item or pickup rate."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'shipping-methods.csv',
                                    methods.data.filter((m) => ids.includes(m.id)),
                                    [
                                        { label: 'Title', value: (m) => m.title },
                                        { label: 'Code', value: (m) => m.code },
                                        { label: 'Kind', value: (m) => m.kind },
                                        { label: 'Zone', value: (m) => zoneName(m.shipping_zone_id) },
                                        { label: 'Amount', value: (m) => amountLabel(m) },
                                        { label: 'Status', value: (m) => (m.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm: 'Delete {count} selected shipping methods? This cannot be undone.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'method',
                            label: 'Method',
                            sortValue: (m) => m.title,
                            render: (m) => (
                                <span className="font-medium">
                                    {m.title}
                                    <span className="block text-xs font-normal text-[var(--color-muted)]">
                                        {m.code}
                                    </span>
                                </span>
                            ),
                        },
                        {
                            key: 'kind',
                            label: 'Kind',
                            hideOnMobile: true,
                            sortValue: (m) => m.kind,
                            render: (m) => <span className="capitalize">{m.kind.replace('_', ' ')}</span>,
                        },
                        {
                            key: 'zone',
                            label: 'Zone',
                            hideOnMobile: true,
                            sortValue: (m) => zoneName(m.shipping_zone_id),
                            render: (m) => zoneName(m.shipping_zone_id),
                        },
                        {
                            key: 'amount',
                            label: 'Amount',
                            sortValue: (m) => m.amount_cents,
                            render: (m) => amountLabel(m),
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (m) => (m.is_active ? 'active' : 'inactive'),
                            render: (m) => (
                                <StatusBadge tone={m.is_active ? 'moss' : 'slate'}>
                                    {m.is_active ? 'Active' : 'Inactive'}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (m) => (
                                <div className="flex justify-end gap-2">
                                    <Link href={`/admin/shipping/${m.id}/edit`} className={secondaryButtonClass}>
                                        Edit
                                    </Link>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(m)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {methods.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <Link href="/admin/shipping/create" className={primaryButtonClass}>
                            New shipping method
                        </Link>
                    </div>
                )}
                <Pagination paginator={methods} />
            </div>
        </AdminLayout>
    );
}
