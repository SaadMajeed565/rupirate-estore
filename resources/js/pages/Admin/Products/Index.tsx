import { Head, Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import { formatDateShort } from '../../../lib/date';
import { formatMoney } from '../../../lib/money';
import type { Category, Paginator, Product } from '../../../types';

type Filters = { q: string; category: number | null; status: string; sort: string };

type Props = {
    products: Paginator<Product>;
    categories: Category[];
    filters: Filters;
};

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
    const [selected, setSelected] = useState<number[]>([]);
    const [bulkAction, setBulkAction] = useState('');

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

        setSelected([]);
        router.get('/admin/products', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    function toggleAll(checked: boolean) {
        setSelected(checked ? products.data.map((product) => product.id) : []);
    }

    function toggleOne(id: number, checked: boolean) {
        setSelected((current) => (checked ? [...current, id] : current.filter((value) => value !== id)));
    }

    function applyBulk() {
        if (!bulkAction || selected.length === 0) return;
        if (
            bulkAction === 'delete' &&
            !confirm(`Delete ${selected.length} selected products? This cannot be undone.`)
        ) {
            return;
        }
        router.post(
            '/admin/products/bulk',
            { action: bulkAction, ids: selected },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setSelected([]);
                    setBulkAction('');
                },
            },
        );
    }

    const allSelected = products.data.length > 0 && products.data.every((product) => selected.includes(product.id));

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

            <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                        <form onSubmit={submitSearch} className="flex w-full max-w-md gap-2">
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
                                className={`${selectClass} w-auto`}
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
                                className={`${selectClass} w-auto`}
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
                                className={`${selectClass} w-auto`}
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
                                        setSelected([]);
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

                {selected.length > 0 && (
                    <div className="flex flex-col gap-3 border-b border-[var(--color-line)] bg-[#faf8f4] px-6 py-3 sm:flex-row sm:items-center sm:justify-between">
                        <p className="text-sm text-[var(--color-muted)]">
                            <span className="font-medium text-[var(--color-ink)]">{selected.length}</span> selected
                        </p>
                        <div className="flex flex-wrap items-center gap-2">
                            <select
                                value={bulkAction}
                                onChange={(e) => setBulkAction(e.target.value)}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="">Bulk action...</option>
                                <option value="activate">Activate</option>
                                <option value="deactivate">Deactivate</option>
                                <option value="feature">Mark featured</option>
                                <option value="unfeature">Remove featured</option>
                                <option value="delete">Delete</option>
                            </select>
                            <button
                                type="button"
                                disabled={!bulkAction}
                                onClick={applyBulk}
                                className="rounded-full bg-[var(--color-ink)] px-4 py-2.5 text-sm font-medium text-white disabled:opacity-40"
                            >
                                Apply
                            </button>
                            <button
                                type="button"
                                onClick={() => setSelected([])}
                                className="rounded-full px-3 py-2 text-xs text-[var(--color-muted)] underline underline-offset-4"
                            >
                                Clear
                            </button>
                        </div>
                    </div>
                )}

                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-[#faf8f4] text-[var(--color-muted)]">
                            <tr>
                                <th className="w-10 px-6 py-3">
                                    <input
                                        type="checkbox"
                                        aria-label="Select all products"
                                        checked={allSelected}
                                        onChange={(e) => toggleAll(e.target.checked)}
                                        className="h-4 w-4 accent-[var(--color-moss)]"
                                    />
                                </th>
                                <th className="px-4 py-3 font-medium">Product</th>
                                <th className="px-4 py-3 font-medium">Category</th>
                                <th className="px-4 py-3 font-medium">Price</th>
                                <th className="px-4 py-3 font-medium">Stock</th>
                                <th className="px-4 py-3 font-medium">Status</th>
                                <th className="px-4 py-3 font-medium">Added</th>
                                <th className="px-6 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {products.data.length === 0 ? (
                                <tr>
                                    <td colSpan={8} className="px-6 py-14 text-center">
                                        <p className="font-serif text-2xl tracking-tight">No products found</p>
                                        <p className="mt-2 text-sm text-[var(--color-muted)]">
                                            {filters.q || filters.category != null || filters.status
                                                ? 'Try changing your search or filters.'
                                                : 'Add your first product to bring the storefront to life.'}
                                        </p>
                                        <Link href="/admin/products/create" className={`${primaryButtonClass} mt-5`}>
                                            <span className="inline-flex items-center gap-1.5">
                                                <Plus size={15} strokeWidth={1.9} />
                                                New product
                                            </span>
                                        </Link>
                                    </td>
                                </tr>
                            ) : (
                                products.data.map((product) => (
                                    <tr key={product.id} className="border-t border-[var(--color-line)] align-middle">
                                        <td className="px-6 py-4">
                                            <input
                                                type="checkbox"
                                                aria-label={`Select ${product.name}`}
                                                checked={selected.includes(product.id)}
                                                onChange={(e) => toggleOne(product.id, e.target.checked)}
                                                className="h-4 w-4 accent-[var(--color-moss)]"
                                            />
                                        </td>
                                        <td className="px-4 py-4">
                                            <div className="flex items-center gap-3">
                                                <div className="h-11 w-11 shrink-0 overflow-hidden rounded-[2px] bg-[#ece7df]">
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
                                                    <p className="truncate font-medium text-[var(--color-ink)]">
                                                        {product.name}
                                                    </p>
                                                    <p className="mt-0.5 truncate text-xs text-[var(--color-muted)]">
                                                        {product.sku ? `${product.sku} · ` : ''}
                                                        {product.slug}
                                                    </p>
                                                </div>
                                            </div>
                                        </td>
                                        <td className="px-4 py-4 text-[var(--color-muted)]">
                                            {product.category?.name ?? '—'}
                                        </td>
                                        <td className="px-4 py-4">
                                            <span className="text-[var(--color-ink)]">
                                                {formatMoney(product.price_cents)}
                                            </span>
                                            {product.compare_at_price_cents != null &&
                                                product.compare_at_price_cents > product.price_cents && (
                                                    <span className="ml-2 text-xs text-[var(--color-muted)] line-through">
                                                        {formatMoney(product.compare_at_price_cents)}
                                                    </span>
                                                )}
                                        </td>
                                        <td className="px-4 py-4">
                                            {product.stock <= 0 ? (
                                                <StatusBadge tone="clay">Out of stock</StatusBadge>
                                            ) : product.stock <= 10 ? (
                                                <StatusBadge tone="amber">{product.stock} low</StatusBadge>
                                            ) : (
                                                <span className="text-[var(--color-muted)]">{product.stock}</span>
                                            )}
                                        </td>
                                        <td className="px-4 py-4">
                                            <div className="flex flex-wrap items-center gap-1.5">
                                                <StatusBadge tone={product.is_active ? 'moss' : 'slate'}>
                                                    {product.is_active ? 'Active' : 'Inactive'}
                                                </StatusBadge>
                                                {product.is_featured && (
                                                    <StatusBadge tone="amber">Featured</StatusBadge>
                                                )}
                                            </div>
                                        </td>
                                        <td className="px-4 py-4 text-xs text-[var(--color-muted)]">
                                            {formatDateShort(product.created_at)}
                                        </td>
                                        <td className="px-6 py-4">
                                            <div className="flex items-center justify-end gap-3 text-xs">
                                                <Link
                                                    href={`/products/${product.slug}`}
                                                    className="text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                                                >
                                                    View
                                                </Link>
                                                <Link
                                                    href={`/admin/products/${product.slug}/edit`}
                                                    className="font-medium text-[var(--color-moss)] hover:underline"
                                                >
                                                    Edit
                                                </Link>
                                                <button
                                                    type="button"
                                                    onClick={() => {
                                                        if (
                                                            confirm(`Delete "${product.name}"? This cannot be undone.`)
                                                        ) {
                                                            router.delete(`/admin/products/${product.slug}`, {
                                                                preserveScroll: true,
                                                            });
                                                        }
                                                    }}
                                                    className="text-[#b45443] hover:underline"
                                                >
                                                    Delete
                                                </button>
                                            </div>
                                        </td>
                                    </tr>
                                ))
                            )}
                        </tbody>
                    </table>
                </div>

                <Pagination paginator={products} />
            </div>
        </AdminLayout>
    );
}
