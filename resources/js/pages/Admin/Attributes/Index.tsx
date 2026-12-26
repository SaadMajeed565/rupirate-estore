import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { catalogStructureTabs } from '../../../components/admin/hubs';
import type { Paginator, CatalogAttribute } from '../../../types';

type Props = {
    attributes: Paginator<CatalogAttribute>;
    filters: { q?: string | null; kind?: string | null; sort?: string | null };
};
const kinds = ['text', 'textarea', 'select', 'multiselect', 'boolean', 'price', 'date', 'image', 'file'];

export default function Index({ attributes, filters }: Props) {
    const q = filters.q ?? '';
    const kind = filters.kind ?? '';
    const sort = filters.sort ?? 'position';
    function apply(next: Partial<{ q: string; kind: string; sort: string }>) {
        router.get(
            '/admin/catalog-structure',
            { tab: 'attributes', q, kind, sort, ...next },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }
    function destroy(attribute: CatalogAttribute) {
        if (!confirm(`Delete attribute "${attribute.name}"? Its options will be removed.`)) return;
        router.delete(`/admin/attributes/${attribute.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/attributes', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Catalog structure" active="catalog-structure">
            <AdminTabs tabs={catalogStructureTabs} active="attributes" label="Catalog structure" />
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Attributes</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Reusable product attributes and their options.
                    </p>
                </div>
                <Link href="/admin/attributes/create" className={primaryButtonClass}>
                    New attribute
                </Link>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <form
                        className="grid gap-3 md:grid-cols-[1fr_180px_180px_auto]"
                        onSubmit={(e) => {
                            e.preventDefault();
                            const qValue = new FormData(e.currentTarget).get('q');
                            apply({ q: typeof qValue === 'string' ? qValue : '' });
                        }}
                    >
                        <input name="q" defaultValue={q} placeholder="Search name or code..." className={inputClass} />
                        <select
                            value={kind}
                            onChange={(e) => apply({ kind: e.target.value })}
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="">All types</option>
                            {kinds.map((k) => (
                                <option key={k} value={k}>
                                    {k}
                                </option>
                            ))}
                        </select>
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
                    id="admin-attributes"
                    rows={attributes.data}
                    rowId={(attribute) => attribute.id}
                    emptyTitle="No attributes found"
                    emptyHint="Create attributes like color or size to structure your catalog."
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'attributes.csv',
                                    attributes.data.filter((a) => ids.includes(a.id)),
                                    [
                                        { label: 'Name', value: (a) => a.name },
                                        { label: 'Code', value: (a) => a.code },
                                        { label: 'Type', value: (a) => a.kind },
                                        { label: 'Options', value: (a) => a.options_count ?? 0 },
                                        { label: 'Configurable', value: (a) => (a.is_configurable ? 'Yes' : 'No') },
                                        { label: 'Filterable', value: (a) => (a.is_filterable ? 'Yes' : 'No') },
                                        { label: 'Required', value: (a) => (a.is_required ? 'Yes' : 'No') },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm: 'Delete {count} selected attributes? Their options will be removed.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'attribute',
                            label: 'Attribute',
                            sortValue: (a) => a.name,
                            render: (a) => (
                                <>
                                    <p className="font-medium">{a.name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{a.code}</p>
                                </>
                            ),
                        },
                        {
                            key: 'type',
                            label: 'Type',
                            hideOnMobile: true,
                            sortValue: (a) => a.kind,
                            render: (a) => <span className="capitalize">{a.kind}</span>,
                        },
                        {
                            key: 'options',
                            label: 'Options',
                            hideOnMobile: true,
                            sortValue: (a) => a.options_count ?? 0,
                            render: (a) => a.options_count ?? 0,
                        },
                        {
                            key: 'flags',
                            label: 'Flags',
                            hideOnMobile: true,
                            sortValue: (a) =>
                                [
                                    a.is_configurable && 'configurable',
                                    a.is_filterable && 'filterable',
                                    a.is_required && 'required',
                                ]
                                    .filter(Boolean)
                                    .join(' '),
                            render: (a) => (
                                <div className="flex flex-wrap gap-1.5">
                                    {a.is_configurable && <StatusBadge tone="moss">configurable</StatusBadge>}
                                    {a.is_filterable && <StatusBadge tone="sky">filterable</StatusBadge>}
                                    {a.is_required && <StatusBadge tone="amber">required</StatusBadge>}
                                </div>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (a) => (
                                <div className="flex justify-end gap-2">
                                    <Link href={`/admin/attributes/${a.id}/edit`} className={secondaryButtonClass}>
                                        Edit
                                    </Link>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(a)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {attributes.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <Link href="/admin/attributes/create" className={primaryButtonClass}>
                            Create attribute
                        </Link>
                    </div>
                )}
                <Pagination paginator={attributes} />
            </div>
        </AdminLayout>
    );
}
