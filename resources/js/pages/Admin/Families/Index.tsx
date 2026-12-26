import { router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import FamilyForm from '../../../components/admin/FamilyForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import AdminTabs from '../../../components/admin/AdminTabs';
import { catalogStructureTabs } from '../../../components/admin/hubs';
import type { Paginator, AttributeFamily, CatalogAttribute } from '../../../types';

type Props = {
    families: Paginator<AttributeFamily>;
    filters: { q?: string | null; sort?: string | null };
    attributes: CatalogAttribute[];
    assignedByFamily: Record<string, number[]>;
};

export default function Index({ families, filters, attributes, assignedByFamily }: Props) {
    const [drawer, setDrawer] = useDrawer(families.data, (f) => String(f.id));
    const q = filters.q ?? '';
    const sort = filters.sort ?? 'position';
    function apply(next: Partial<{ q: string; sort: string }>) {
        router.get(
            '/admin/catalog-structure',
            { tab: 'families', q, sort, ...next },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }
    function destroy(family: AttributeFamily) {
        if (!confirm(`Delete family "${family.name}"? Products keep selling; their family is cleared.`)) return;
        router.delete(`/admin/families/${family.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/families', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Catalog structure" active="catalog-structure">
            <AdminTabs tabs={catalogStructureTabs} active="families" label="Catalog structure" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Attribute families</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Groups of attributes for each kind of product.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New family
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <form
                        className="grid gap-3 md:grid-cols-[1fr_180px_auto]"
                        onSubmit={(e) => {
                            e.preventDefault();
                            const qValue = new FormData(e.currentTarget).get('q');
                            apply({ q: typeof qValue === 'string' ? qValue : '' });
                        }}
                    >
                        <input name="q" defaultValue={q} placeholder="Search name or code..." className={inputClass} />
                        <select
                            value={sort}
                            onChange={(e) => apply({ sort: e.target.value })}
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="position">Position</option>
                            <option value="name">Name</option>
                            <option value="newest">Newest</option>
                            <option value="oldest">Oldest</option>
                        </select>
                        <button type="submit" className={secondaryButtonClass}>
                            Search
                        </button>
                    </form>
                </div>
                <DataGrid
                    id="admin-families"
                    rows={families.data}
                    rowId={(family) => family.id}
                    emptyTitle="No families found"
                    emptyHint="Create a family to group the attributes a product type uses."
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'families.csv',
                                    families.data.filter((f) => ids.includes(f.id)),
                                    [
                                        { label: 'Name', value: (f) => f.name },
                                        { label: 'Code', value: (f) => f.code },
                                        { label: 'Attributes', value: (f) => f.attributes_count ?? 0 },
                                        { label: 'Position', value: (f) => f.position ?? 0 },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm:
                                'Delete {count} selected families? Products keep selling; their family is cleared.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'family',
                            label: 'Family',
                            sortValue: (f) => f.name,
                            render: (f) => (
                                <>
                                    <p className="font-medium">{f.name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{f.code}</p>
                                </>
                            ),
                        },
                        {
                            key: 'attributes',
                            label: 'Attributes',
                            hideOnMobile: true,
                            sortValue: (f) => f.attributes_count ?? 0,
                            render: (f) => f.attributes_count ?? 0,
                        },
                        {
                            key: 'position',
                            label: 'Position',
                            hideOnMobile: true,
                            sortValue: (f) => f.position ?? 0,
                            render: (f) => f.position ?? 0,
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (f) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(f)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(f)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {families.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            Create family
                        </button>
                    </div>
                )}
                <Pagination paginator={families} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New family' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <FamilyForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        family={drawer === 'new' ? undefined : drawer}
                        attributes={attributes}
                        assignedAttributeIds={drawer === 'new' ? [] : (assignedByFamily[String(drawer.id)] ?? [])}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
