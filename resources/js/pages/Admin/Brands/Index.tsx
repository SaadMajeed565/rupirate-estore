import { router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, inputClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import BrandForm from '../../../components/admin/BrandForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import type { Paginator, Brand } from '../../../types';

type Props = { brands: Paginator<Brand>; filters: { q?: string | null; status?: string | null; sort?: string | null } };

export default function Index({ brands, filters }: Props) {
    const [drawer, setDrawer] = useDrawer(brands.data, (b) => b.slug);
    const q = filters.q ?? '';
    const status = filters.status ?? '';
    const sort = filters.sort ?? 'name';
    function apply(next: Partial<{ q: string; status: string; sort: string }>) {
        router.get(
            '/admin/brands',
            { q, status, sort, ...next },
            { preserveState: true, preserveScroll: true, replace: true },
        );
    }
    function destroy(brand: Brand) {
        if (!confirm(`Delete brand "${brand.name}"? Its products keep selling; their brand is cleared.`)) return;
        router.delete(`/admin/brands/${brand.slug}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/brands', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Brands" active="brands">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Brands</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">Makers your customers can shop by.</p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New brand
                </button>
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
                        <input name="q" defaultValue={q} placeholder="Search name or slug..." className={inputClass} />
                        <select
                            value={status}
                            onChange={(e) => apply({ status: e.target.value })}
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="">All statuses</option>
                            <option value="active">Active</option>
                            <option value="inactive">Inactive</option>
                        </select>
                        <select
                            value={sort}
                            onChange={(e) => apply({ sort: e.target.value })}
                            className={`${inputClass} bg-surface`}
                        >
                            <option value="name">Name</option>
                            <option value="products">Most products</option>
                            <option value="newest">Newest</option>
                            <option value="oldest">Oldest</option>
                        </select>
                        <button type="submit" className={secondaryButtonClass}>
                            Search
                        </button>
                    </form>
                </div>
                <DataGrid
                    id="admin-brands"
                    rows={brands.data}
                    rowId={(brand) => brand.id}
                    emptyTitle="No brands found"
                    emptyHint="Create brands so customers can shop by maker."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'brands.csv',
                                    brands.data.filter((b) => ids.includes(b.id)),
                                    [
                                        { label: 'Name', value: (b) => b.name },
                                        { label: 'Slug', value: (b) => b.slug },
                                        { label: 'Products', value: (b) => b.products_count ?? 0 },
                                        { label: 'Status', value: (b) => (b.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm:
                                'Delete {count} selected brands? Their products keep selling; their brand is cleared.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'brand',
                            label: 'Brand',
                            sortValue: (b) => b.name,
                            render: (b) => (
                                <>
                                    <p className="font-medium">{b.name}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{b.slug}</p>
                                </>
                            ),
                        },
                        {
                            key: 'products',
                            label: 'Products',
                            hideOnMobile: true,
                            sortValue: (b) => b.products_count ?? 0,
                            render: (b) => b.products_count ?? 0,
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (b) => (b.is_active ? 'active' : 'inactive'),
                            render: (b) => (
                                <StatusBadge tone={b.is_active ? 'moss' : 'slate'}>
                                    {b.is_active ? 'Active' : 'Inactive'}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (b) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(b)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    <button
                                        type="button"
                                        className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                        onClick={() => destroy(b)}
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                {brands.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                            Create brand
                        </button>
                    </div>
                )}
                <Pagination paginator={brands} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New brand' : `Edit ${drawer.name}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <BrandForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        brand={drawer === 'new' ? undefined : drawer}
                        productCount={drawer === 'new' ? undefined : drawer.products_count}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
