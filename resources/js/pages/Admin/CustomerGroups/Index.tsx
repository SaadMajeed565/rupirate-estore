import { Link, router } from '@inertiajs/react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import CustomerGroupForm from '../../../components/admin/CustomerGroupForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import type { CustomerGroup, GroupPriceRule, Product } from '../../../types';

export default function Index({
    groups,
    products,
    pricesByGroup,
}: {
    groups: CustomerGroup[];
    products: Pick<Product, 'id' | 'name' | 'slug' | 'price_cents'>[];
    pricesByGroup: Record<string, GroupPriceRule[]>;
}) {
    const [drawer, setDrawer] = useDrawer(groups, (g) => String(g.id));
    function destroy(group: CustomerGroup) {
        if (!confirm(`Delete group "${group.name}"? Members fall back to the default group.`)) return;
        router.delete(`/admin/customer-groups/${group.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Customer groups" active="customer-groups">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl">Customer groups</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Segment customers and give each group its own product prices. Guests use the default group.{' '}
                        Quantity-based pricing lives in{' '}
                        <Link
                            href="/admin/promotions?tab=tier-prices"
                            className="font-medium text-[var(--color-moss)] hover:underline"
                        >
                            Promotions &amp; pricing → Tier prices
                        </Link>
                        .
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New group
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-customer-groups"
                    rows={groups}
                    rowId={(group) => group.id}
                    pageSize={15}
                    searchText={(g) => `${g.name} ${g.code}`}
                    searchPlaceholder="Search groups..."
                    emptyTitle="No groups found"
                    emptyHint="Try changing your search, or create a new group."
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'customer-groups.csv',
                                    groups.filter((g) => ids.includes(g.id)),
                                    [
                                        { label: 'Name', value: (g) => g.name },
                                        { label: 'Code', value: (g) => g.code },
                                        { label: 'Members', value: (g) => g.members_count ?? 0 },
                                        { label: 'Price rules', value: (g) => g.prices_count ?? 0 },
                                        { label: 'Status', value: (g) => (g.is_default ? 'Default' : 'Segment') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'group',
                            label: 'Group',
                            sortValue: (g) => g.name,
                            render: (g) => (
                                <>
                                    <p className="font-medium">{g.name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{g.code}</p>
                                </>
                            ),
                        },
                        {
                            key: 'members',
                            label: 'Members',
                            hideOnMobile: true,
                            sortValue: (g) => g.members_count ?? 0,
                            render: (g) => g.members_count ?? 0,
                        },
                        {
                            key: 'prices',
                            label: 'Price rules',
                            hideOnMobile: true,
                            sortValue: (g) => g.prices_count ?? 0,
                            render: (g) => g.prices_count ?? 0,
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (g) => (g.is_default ? 'default' : 'segment'),
                            render: (g) =>
                                g.is_default ? (
                                    <StatusBadge tone="moss">Default</StatusBadge>
                                ) : (
                                    <StatusBadge tone="slate">Segment</StatusBadge>
                                ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (g) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(g)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    {!g.is_default && (
                                        <button
                                            type="button"
                                            onClick={() => destroy(g)}
                                            className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        >
                                            Delete
                                        </button>
                                    )}
                                </div>
                            ),
                        },
                    ]}
                />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New group' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <CustomerGroupForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        group={drawer === 'new' ? undefined : drawer}
                        prices={drawer === 'new' ? [] : (pricesByGroup[String(drawer.id)] ?? [])}
                        products={products}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
