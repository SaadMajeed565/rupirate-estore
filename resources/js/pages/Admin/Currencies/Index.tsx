import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import CurrencyForm from '../../../components/admin/CurrencyForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import AdminTabs from '../../../components/admin/AdminTabs';
import { marketsTabs } from '../../../components/admin/hubs';
import type { Paginator, StoreCurrency } from '../../../types';

type Props = { currencies: Paginator<StoreCurrency> };

export default function Index({ currencies }: Props) {
    const [drawer, setDrawer] = useDrawer(currencies.data, (c) => String(c.id));
    function destroy(item: StoreCurrency) {
        if (!confirm(`Delete currency "${item.code}"?`)) return;
        router.delete(`/admin/currencies/${item.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/currencies', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Markets" active="markets">
            <AdminTabs tabs={marketsTabs} active="currencies" label="Markets" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Currencies</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Display currencies converted from base-currency prices.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New currency
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-currencies"
                    rows={currencies.data}
                    rowId={(item) => item.id}
                    emptyTitle="Nothing here yet"
                    emptyHint="Add a display currency converted from base-currency prices."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'currencies.csv',
                                    currencies.data.filter((c) => ids.includes(c.id)),
                                    [
                                        { label: 'Name', value: (c) => c.name },
                                        { label: 'Code', value: (c) => c.code },
                                        { label: 'Symbol', value: (c) => c.symbol },
                                        { label: 'Rate vs base', value: (c) => c.exchange_rate },
                                        { label: 'Base', value: (c) => (c.is_base ? 'Yes' : 'No') },
                                        { label: 'Status', value: (c) => (c.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'currency',
                            label: 'Currency',
                            sortValue: (c) => c.name,
                            render: (c) => (
                                <span className="font-medium">
                                    {c.name}
                                    {c.is_base ? ' (base)' : ''}
                                </span>
                            ),
                        },
                        {
                            key: 'code',
                            label: 'Code',
                            hideOnMobile: true,
                            sortValue: (c) => c.code,
                            render: (c) => `${c.code} ${c.symbol}`,
                        },
                        {
                            key: 'rate',
                            label: 'Rate vs base',
                            hideOnMobile: true,
                            sortValue: (c) => Number(c.exchange_rate) || 0,
                            render: (c) => c.exchange_rate,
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
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (c) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(c)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(c)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {currencies.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            New currency
                        </button>
                    </div>
                )}
                <Pagination paginator={currencies} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New currency' : `Edit ${drawer.code}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <CurrencyForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        currency={drawer === 'new' ? undefined : drawer}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
