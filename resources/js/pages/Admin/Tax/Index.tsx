import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import TaxForm from '../../../components/admin/TaxForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import type { Paginator, TaxCategory, TaxRate } from '../../../types';

type Props = { taxCategories: Paginator<TaxCategory>; ratesByCategory: Record<string, TaxRate[]> };

export default function Index({ taxCategories, ratesByCategory }: Props) {
    const [drawer, setDrawer] = useDrawer(taxCategories.data, (t) => String(t.id));
    function destroy(item: TaxCategory) {
        if (!confirm(`Delete tax category "${item.name}"? Products using it become untaxed.`)) return;
        router.delete(`/admin/tax/${item.id}`, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Tax categories" active="tax">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Tax categories</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Tax categories and their rates by country, state and postcode.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New tax category
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-tax-categories"
                    rows={taxCategories.data}
                    rowId={(item) => item.id}
                    emptyTitle="Nothing here yet"
                    emptyHint="Create a tax category to set rates by country, state and postcode."
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'tax-categories.csv',
                                    taxCategories.data.filter((t) => ids.includes(t.id)),
                                    [
                                        { label: 'Name', value: (t) => t.name },
                                        { label: 'Code', value: (t) => t.code },
                                        { label: 'Description', value: (t) => t.description ?? '' },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm: 'Delete {count} selected tax categories? Products using them become untaxed.',
                            run: (ids) =>
                                router.post(
                                    '/admin/bulk/tax-categories',
                                    { action: 'delete', ids },
                                    { preserveScroll: true },
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'category',
                            label: 'Category',
                            sortValue: (t) => t.name,
                            render: (t) => <span className="font-medium">{t.name}</span>,
                        },
                        {
                            key: 'code',
                            label: 'Code',
                            hideOnMobile: true,
                            sortValue: (t) => t.code,
                            render: (t) => t.code,
                        },
                        {
                            key: 'description',
                            label: 'Description',
                            hideOnMobile: true,
                            sortValue: (t) => t.description ?? '',
                            render: (t) => t.description ?? '—',
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (t) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(t)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(t)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {taxCategories.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            New tax category
                        </button>
                    </div>
                )}
                <Pagination paginator={taxCategories} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New tax category' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <TaxForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        taxCategory={drawer === 'new' ? undefined : drawer}
                        rates={drawer === 'new' ? [] : (ratesByCategory[String(drawer.id)] ?? [])}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
