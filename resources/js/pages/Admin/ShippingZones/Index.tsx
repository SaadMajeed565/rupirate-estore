import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import ShippingZoneForm from '../../../components/admin/ShippingZoneForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import AdminTabs from '../../../components/admin/AdminTabs';
import { shippingTabs } from '../../../components/admin/hubs';
import type { Paginator, ShippingZone, ShippingZoneRegion } from '../../../types';

export default function Index({
    zones,
    regionsByZone,
}: {
    zones: Paginator<ShippingZone>;
    regionsByZone: Record<string, ShippingZoneRegion[]>;
}) {
    const [drawer, setDrawer] = useDrawer(zones.data, (z) => String(z.id));
    function destroy(item: ShippingZone) {
        if (!confirm(`Delete shipping zone "${item.name}"? Methods limited to it become available everywhere.`)) return;
        router.delete(`/admin/shipping-zones/${item.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/shipping-zones', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Shipping" active="shipping">
            <AdminTabs tabs={shippingTabs} active="zones" label="Shipping" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Shipping zones</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Country, state and postcode regions that shipping methods can be limited to.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New shipping zone
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-shipping-zones"
                    rows={zones.data}
                    rowId={(item) => item.id}
                    emptyTitle="Nothing here yet"
                    emptyHint="Without zones, every shipping method is available everywhere."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'shipping-zones.csv',
                                    zones.data.filter((z) => ids.includes(z.id)),
                                    [
                                        { label: 'Name', value: (z) => z.name },
                                        { label: 'Code', value: (z) => z.code },
                                        { label: 'Status', value: (z) => (z.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm:
                                'Delete {count} selected shipping zones? Methods limited to them become available everywhere.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'zone',
                            label: 'Zone',
                            sortValue: (z) => z.name,
                            render: (z) => <span className="font-medium">{z.name}</span>,
                        },
                        {
                            key: 'code',
                            label: 'Code',
                            hideOnMobile: true,
                            sortValue: (z) => z.code,
                            render: (z) => z.code,
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (z) => (z.is_active ? 'active' : 'inactive'),
                            render: (z) => (
                                <StatusBadge tone={z.is_active ? 'moss' : 'slate'}>
                                    {z.is_active ? 'Active' : 'Inactive'}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (z) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(z)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(z)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {zones.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            New shipping zone
                        </button>
                    </div>
                )}
                <Pagination paginator={zones} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New shipping zone' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <ShippingZoneForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        zone={drawer === 'new' ? undefined : drawer}
                        regions={drawer === 'new' ? [] : (regionsByZone[String(drawer.id)] ?? [])}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
