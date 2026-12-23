import { Head, Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import DataGrid from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, primaryButtonClass, filterSelectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDateShort } from '../../../lib/date';
import { formatMoney } from '../../../lib/money';
import type { Category, Paginator, Product } from '../../../types';

type Filters = { q: string; category: number | null; status: string; sort: string };
type Props = { products: Paginator<Product>; categories: Category[]; filters: Filters };

const statusOptions = [
    { value: '', label: 'All statuses' },
    { value: 'active', label: 'Active' },
    { value: 'inactive', label: 'Inactive' },
    { value: 'featured', label: 'Featured' },
    { value: 'low_stock', label: 'Low stock (≤ 10)' },
    { value: 'out_of_stock', label: 'Out of stock' },
];

const sortOptions = [
    { value: 'newest', label: 'Newest first' },
    { value: 'oldest', label: 'Oldest first' },
    { value: 'name', label: 'Name A–Z' },
    { value: 'price_asc', label: 'Price: low to high' },
    { value: 'price_desc', label: 'Price: high to low' },
    { value: 'stock_asc', label: 'Stock: low to high' },
    { value: 'stock_desc', label: 'Stock: high to low' },
];

export default function AdminProducts({ products, categories, filters }: Props) {
    const [q, setQ] = useState(filters.q ?? '');

    function navigate(overrides: { q?: string; category?: number | null; status?: string; sort?: string }) {
        const next = {
            q: overrides.q ?? q,
            category: overrides.category ?? filters.category ?? null,
            status: overrides.status ?? filters.status ?? '',
            sort: overrides.sort ?? filters.sort ?? 'newest',
        };
        const params: Record<string, string> = {};
        if (next.q.trim()) params.q = next.q.trim();
        if (next.category != null) params.category = String(next.category);
        if (next.status) params.status = next.status;
        if (next.sort && next.sort !== 'newest') params.sort = next.sort;
        router.get('/admin/products', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/products/bulk', { action, ids }, { preserveScroll: true });

    return (
        <AdminLayout
            title="Products"
            active="products"
            actions={
                <Link href="/admin/products/create" className={primaryButtonClass}>
                    <span className="inline-flex items-center gap-1.5">
                        <Plus size={15} strokeWidth={1.9} />
                        New product
                    </span>
                </Link>
            }
        >
            <Head title="Admin Products" />
            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                        <form
                            onSubmit={(e) => {
                                e.preventDefault();
                                navigate({ q });
                            }}
                            className="flex w-full max-w-md gap-2"
                        >
                            <input
                                value={q}
                                onChange={(e) => setQ(e.target.value)}
                                placeholder="Search name, slug, or SKU..."
                                className={`${inputClass} py-2.5`}
                            />
                            <button className="rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white">
                                Search
                            </button>
                        </form>
                        <div className="flex flex-wrap items-center gap-2">
                            <select
                                value={filters.category ?? ''}
                                onChange={(e) => navigate({ category: e.target.value ? Number(e.target.value) : null })}
                                className={`${filterSelectClass}`}
                            >
                                <option value="">All categories</option>
                                {categories.map((category) => (
                                    <option key={category.id} value={category.id}>
                                        {category.name}
                                    </option>
                                ))}
                            </select>
                            <select
                                value={filters.status ?? ''}
                                onChange={(e) => navigate({ status: e.target.value })}
                                className={`${filterSelectClass}`}
                            >
                                {statusOptions.map((option) => (
                                    <option key={option.value} value={option.value}>
                                        {option.label}
                                    </option>
                                ))}
                            </select>
                            <select
                                value={filters.sort ?? 'newest'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${filterSelectClass}`}
                            >
                                {sortOptions.map((option) => (
                                    <option key={option.value} value={option.value}>
                                        {option.label}
                                    </option>
                                ))}
                            </select>
                            {(filters.q || filters.category != null || filters.status) && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setQ('');
                                        router.get(
                                            '/admin/products',
                                            {},
                                            { preserveState: true, preserveScroll: true, replace: true },
                                        );
                                    }}
                                    className="rounded-full px-3 py-2 text-xs text-[var(--color-muted)] underline underline-offset-4 hover:text-[var(--color-ink)]"
                                >
                                    Reset
                                </button>
                            )}
                        </div>
                    </div>
                </div>

                <DataGrid
                    id="admin-products"
                    rows={products.data}
                    rowId={(product) => product.id}
                    emptyTitle="No products found"
                    emptyHint={
                        filters.q || filters.category != null || filters.status
                            ? 'Try changing your search or filters.'
                            : 'Add your first product to bring the storefront to life.'
                    }
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        { value: 'feature', label: 'Mark featured', run: bulk('feature') },
                        { value: 'unfeature', label: 'Remove featured', run: bulk('unfeature') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) => {
                                window.location.href = `/admin/products/bulk-export?ids=${ids.join(',')}`;
                            },
                        },
                        {
                            value: 'delete',
                            label: 'Delete',
                            confirm: 'Delete {count} selected products? This cannot be undone.',
                            run: bulk('delete'),
                        },
                    ]}
                    columns={[
                        {
                            key: 'product',
                            label: 'Product',
                            sortValue: (product) => product.name,
                            render: (product) => (
                                <div className="flex items-center gap-3">
                                    <div className="h-11 w-11 shrink-0 overflow-hidden rounded-[2px] bg-sand">
                                        {product.image_url ? (
                                            <img
                                                src={product.image_url}
                                                alt={product.name}
                                                className="h-full w-full object-cover"
                                            />
                                        ) : (
                                            <span className="flex h-full w-full items-center justify-center font-serif text-lg text-[var(--color-muted)]">
                                                {product.name.charAt(0)}
                                            </span>
                                        )}
                                    </div>
                                    <div className="min-w-0">
                                        <p className="truncate font-medium text-[var(--color-ink)]">{product.name}</p>
                                        <p className="mt-0.5 truncate text-xs text-[var(--color-muted)]">
                                            {product.sku ? `${product.sku} · ` : ''}
                                            {product.slug}
                                        </p>
                                    </div>
                                </div>
                            ),
                        },
                        {
                            key: 'category',
                            label: 'Category',
                            sortValue: (p) => p.category?.name ?? '',
                            render: (p) => <span className="text-[var(--color-muted)]">{p.category?.name ?? '—'}</span>,
                        },
                        {
                            key: 'type',
                            label: 'Type',
                            sortValue: (p) => p.product_type ?? 'simple',
                            render: (p) => (
                                <span className="text-[var(--color-muted)] capitalize">
                                    {(p.product_type ?? 'simple').replace('_', ' ')}
                                </span>
                            ),
                        },
                        {
                            key: 'price',
                            label: 'Price',
                            sortValue: (p) => p.price_cents,
                            render: (p) => (
                                <>
                                    <span className="text-[var(--color-ink)]">{formatMoney(p.price_cents)}</span>
                                    {p.compare_at_price_cents != null && p.compare_at_price_cents > p.price_cents && (
                                        <span className="ml-2 text-xs text-[var(--color-muted)] line-through">
                                            {formatMoney(p.compare_at_price_cents)}
                                        </span>
                                    )}
                                </>
                            ),
                        },
                        {
                            key: 'stock',
                            label: 'Stock',
                            sortValue: (p) => p.stock,
                            render: (p) =>
                                p.product_type != null && p.product_type !== 'simple' ? (
                                    <span
                                        className="text-[var(--color-muted)]"
                                        title="Stock is managed on variants or components"
                                    >
                                        —
                                    </span>
                                ) : p.stock <= 0 ? (
                                    <StatusBadge tone="clay">Out of stock</StatusBadge>
                                ) : p.stock <= 10 ? (
                                    <StatusBadge tone="amber">{p.stock} low</StatusBadge>
                                ) : (
                                    <span className="text-[var(--color-muted)]">{p.stock}</span>
                                ),
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (p) => (p.is_active ? 'active' : 'inactive'),
                            render: (p) => (
                                <div className="flex flex-wrap items-center gap-1.5">
                                    <StatusBadge tone={p.is_active ? 'moss' : 'slate'}>
                                        {p.is_active ? 'Active' : 'Inactive'}
                                    </StatusBadge>
                                    {p.is_featured && <StatusBadge tone="amber">Featured</StatusBadge>}
                                </div>
                            ),
                        },
                        {
                            key: 'added',
                            label: 'Added',
                            sortValue: (p) => p.created_at ?? '',
                            render: (p) => (
                                <span className="text-xs text-[var(--color-muted)]">
                                    {formatDateShort(p.created_at)}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (p) => (
                                <div className="flex items-center justify-end gap-3 text-xs">
                                    <Link
                                        href={`/products/${p.slug}`}
                                        className="text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                                    >
                                        View
                                    </Link>
                                    <Link
                                        href={`/admin/products/${p.slug}/edit`}
                                        className="font-medium text-[var(--color-moss)] hover:underline"
                                    >
                                        Edit
                                    </Link>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            confirm(`Delete "${p.name}"? This cannot be undone.`) &&
                                            router.delete(`/admin/products/${p.slug}`, { preserveScroll: true })
                                        }
                                        className="text-danger hover:underline"
                                    >
                                        Delete
                                    </button>
                                </div>
                            ),
                        },
                    ]}
                />
                <Pagination paginator={products} />
            </div>
        </AdminLayout>
    );
}
