import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import LocaleForm from '../../../components/admin/LocaleForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import AdminTabs from '../../../components/admin/AdminTabs';
import { marketsTabs } from '../../../components/admin/hubs';
import type { Paginator, StoreLocale } from '../../../types';

type Props = { locales: Paginator<StoreLocale> };

export default function Index({ locales }: Props) {
    const [drawer, setDrawer] = useDrawer(locales.data, (l) => String(l.id));
    function destroy(item: StoreLocale) {
        if (!confirm(`Delete locale "${item.name}" and its translations?`)) return;
        router.delete(`/admin/locales/${item.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/locales', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Markets" active="markets">
            <AdminTabs tabs={marketsTabs} active="locales" label="Markets" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Locales</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Languages the storefront can be browsed in.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New locale
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-locales"
                    rows={locales.data}
                    rowId={(item) => item.id}
                    emptyTitle="Nothing here yet"
                    emptyHint="Add a language the storefront can be browsed in."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'locales.csv',
                                    locales.data.filter((l) => ids.includes(l.id)),
                                    [
                                        { label: 'Name', value: (l) => l.name },
                                        { label: 'Code', value: (l) => l.code },
                                        { label: 'Direction', value: (l) => l.direction },
                                        { label: 'Default', value: (l) => (l.is_default ? 'Yes' : 'No') },
                                        { label: 'Status', value: (l) => (l.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'locale',
                            label: 'Locale',
                            sortValue: (l) => l.name,
                            render: (l) => (
                                <span className="font-medium">
                                    {l.name}
                                    {l.is_default ? ' (default)' : ''}
                                </span>
                            ),
                        },
                        {
                            key: 'code',
                            label: 'Code',
                            hideOnMobile: true,
                            sortValue: (l) => l.code,
                            render: (l) => l.code,
                        },
                        {
                            key: 'direction',
                            label: 'Direction',
                            hideOnMobile: true,
                            sortValue: (l) => l.direction,
                            render: (l) => l.direction,
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (l) => (l.is_active ? 'active' : 'inactive'),
                            render: (l) => (
                                <StatusBadge tone={l.is_active ? 'moss' : 'slate'}>
                                    {l.is_active ? 'Active' : 'Inactive'}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (l) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(l)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(l)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {locales.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            New locale
                        </button>
                    </div>
                )}
                <Pagination paginator={locales} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New locale' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <LocaleForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        locale={drawer === 'new' ? undefined : drawer}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
