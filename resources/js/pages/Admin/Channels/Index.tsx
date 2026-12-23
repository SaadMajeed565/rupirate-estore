import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import ChannelForm from '../../../components/admin/ChannelForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import AdminTabs from '../../../components/admin/AdminTabs';
import { marketsTabs } from '../../../components/admin/hubs';
import type { Paginator, Channel, Category, StoreCurrency, StoreLocale } from '../../../types';

type Props = {
    channels: Paginator<Channel>;
    categories: Category[];
    locales: StoreLocale[];
    currencies: StoreCurrency[];
};

export default function Index({ channels, categories, locales, currencies }: Props) {
    const [drawer, setDrawer] = useDrawer(channels.data, (c) => String(c.id));
    function destroy(item: Channel) {
        if (!confirm(`Delete channel "${item.name}"?`)) return;
        router.delete(`/admin/channels/${item.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/channels', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Markets" active="markets">
            <AdminTabs tabs={marketsTabs} active="channels" label="Markets" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Channels</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Storefronts with their own hostname, language, currency and catalog.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New channel
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-channels"
                    rows={channels.data}
                    rowId={(item) => item.id}
                    emptyTitle="Nothing here yet"
                    emptyHint="Create a channel to give a storefront its own hostname, language, currency and catalog."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'channels.csv',
                                    channels.data.filter((c) => ids.includes(c.id)),
                                    [
                                        { label: 'Name', value: (c) => c.name },
                                        { label: 'Code', value: (c) => c.code },
                                        { label: 'Hostname', value: (c) => c.hostname ?? '' },
                                        { label: 'Default locale', value: (c) => c.default_locale_code ?? '' },
                                        { label: 'Default currency', value: (c) => c.default_currency_code ?? '' },
                                        { label: 'Default', value: (c) => (c.is_default ? 'Yes' : 'No') },
                                        { label: 'Status', value: (c) => (c.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'channel',
                            label: 'Channel',
                            sortValue: (c) => c.name,
                            render: (c) => (
                                <>
                                    <p className="font-medium">
                                        {c.name}
                                        {c.is_default ? ' (default)' : ''}
                                    </p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{c.code}</p>
                                </>
                            ),
                        },
                        {
                            key: 'hostname',
                            label: 'Hostname',
                            hideOnMobile: true,
                            sortValue: (c) => c.hostname ?? '',
                            render: (c) => c.hostname ?? '—',
                        },
                        {
                            key: 'defaults',
                            label: 'Defaults',
                            hideOnMobile: true,
                            sortValue: (c) => `${c.default_locale_code ?? ''} ${c.default_currency_code ?? ''}`,
                            render: (c) =>
                                `${c.default_locale_code ?? 'store locale'} · ${c.default_currency_code ?? 'base currency'}`,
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
                {channels.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            New channel
                        </button>
                    </div>
                )}
                <Pagination paginator={channels} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New channel' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <ChannelForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        channel={drawer === 'new' ? undefined : drawer}
                        categories={categories}
                        locales={locales}
                        currencies={currencies}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
