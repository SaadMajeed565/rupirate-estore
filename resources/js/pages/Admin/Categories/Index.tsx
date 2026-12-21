import { Head, Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, primaryButtonClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import type { Category, Paginator } from '../../../types';

type Filters = { q: string; status: string; sort: string };
type Props = { categories: Paginator<Category>; filters: Filters };

export default function AdminCategories({ categories, filters }: Props) {
    const [q, setQ] = useState(filters.q ?? '');

    function navigate(overrides: { q?: string; status?: string; sort?: string }) {
        const next = {
            q: overrides.q ?? q,
            status: overrides.status ?? filters.status ?? '',
            sort: overrides.sort ?? filters.sort ?? 'name',
        };
        const params: Record<string, string> = {};
        if (next.q.trim()) params.q = next.q.trim();
        if (next.status) params.status = next.status;
        if (next.sort && next.sort !== 'name') params.sort = next.sort;
        router.get('/admin/categories', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    return (
        <AdminLayout
            title="Categories"
            active="categories"
            actions={
                <Link href="/admin/categories/create" className={primaryButtonClass}>
                    <span className="inline-flex items-center gap-1.5">
                        <Plus size={15} strokeWidth={1.9} />
                        New category
                    </span>
                </Link>
            }
        >
            <Head title="Admin Categories" />

            <div className="rounded-[2px] border border-[var(--color-line)] bg-white">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                        <form onSubmit={submitSearch} className="flex w-full max-w-md gap-2">
                            <input
                                value={q}
                                onChange={(e) => setQ(e.target.value)}
                                placeholder="Search categories..."
                                className={`${inputClass} py-2.5`}
                            />
                            <button className="rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white">
                                Search
                            </button>
                        </form>
                        <div className="flex flex-wrap items-center gap-2">
                            <select
                                value={filters.status ?? ''}
                                onChange={(e) => navigate({ status: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="">All statuses</option>
                                <option value="active">Active</option>
                                <option value="inactive">Inactive</option>
                            </select>
                            <select
                                value={filters.sort ?? 'name'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="name">Name A–Z</option>
                                <option value="newest">Newest first</option>
                                <option value="oldest">Oldest first</option>
                                <option value="products">Most products</option>
                            </select>
                            {(filters.q || filters.status) && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setQ('');
                                        router.get(
                                            '/admin/categories',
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

                <div className="overflow-x-auto">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-[#faf8f4] text-[var(--color-muted)]">
                            <tr>
                                <th className="px-6 py-3 font-medium">Category</th>
                                <th className="px-4 py-3 font-medium">Slug</th>
                                <th className="px-4 py-3 font-medium">Products</th>
                                <th className="px-4 py-3 font-medium">Status</th>
                                <th className="px-6 py-3 text-right font-medium">Actions</th>
                            </tr>
                        </thead>
                        <tbody>
                            {categories.data.length === 0 ? (
                                <tr>
                                    <td colSpan={5} className="px-6 py-14 text-center">
                                        <p className="font-serif text-2xl tracking-tight">No categories found</p>
                                        <p className="mt-2 text-sm text-[var(--color-muted)]">
                                            {filters.q || filters.status
                                                ? 'Try changing your search or filters.'
                                                : 'Create categories to organize your catalog.'}
                                        </p>
                                        <Link href="/admin/categories/create" className={`${primaryButtonClass} mt-5`}>
                                            <span className="inline-flex items-center gap-1.5">
                                                <Plus size={15} strokeWidth={1.9} />
                                                New category
                                            </span>
                                        </Link>
                                    </td>
                                </tr>
                            ) : (
                                categories.data.map((category) => {
                                    const count = category.products_count ?? 0;
                                    return (
                                        <tr key={category.id} className="border-t border-[var(--color-line)]">
                                            <td className="px-6 py-4">
                                                <div className="flex items-center gap-3">
                                                    <div className="h-10 w-10 shrink-0 overflow-hidden rounded-[2px] bg-[#ece7df]">
                                                        {category.image_url ? (
                                                            <img
                                                                src={category.image_url}
                                                                alt={category.name}
                                                                className="h-full w-full object-cover"
                                                            />
                                                        ) : (
                                                            <span className="flex h-full w-full items-center justify-center font-serif text-lg text-[var(--color-muted)]">
                                                                {category.name.charAt(0)}
                                                            </span>
                                                        )}
                                                    </div>
                                                    <div>
                                                        <p className="font-medium text-[var(--color-ink)]">
                                                            {category.name}
                                                        </p>
                                                        {category.description && (
                                                            <p className="mt-0.5 line-clamp-1 max-w-xs text-xs text-[var(--color-muted)]">
                                                                {category.description}
                                                            </p>
                                                        )}
                                                    </div>
                                                </div>
                                            </td>
                                            <td className="px-4 py-4 text-xs text-[var(--color-muted)]">
                                                /{category.slug}
                                            </td>
                                            <td className="px-4 py-4">
                                                <Link
                                                    href={`/admin/products?category=${category.id}`}
                                                    className="text-[var(--color-moss)] underline-offset-4 hover:underline"
                                                >
                                                    {count} {count === 1 ? 'product' : 'products'}
                                                </Link>
                                            </td>
                                            <td className="px-4 py-4">
                                                <StatusBadge tone={category.is_active ? 'moss' : 'slate'}>
                                                    {category.is_active ? 'Active' : 'Inactive'}
                                                </StatusBadge>
                                            </td>
                                            <td className="px-6 py-4">
                                                <div className="flex items-center justify-end gap-3 text-xs">
                                                    <Link
                                                        href={`/admin/categories/${category.slug}/edit`}
                                                        className="font-medium text-[var(--color-moss)] hover:underline"
                                                    >
                                                        Edit
                                                    </Link>
                                                    <button
                                                        type="button"
                                                        disabled={count > 0}
                                                        title={
                                                            count > 0
                                                                ? 'Move or delete this category’s products first'
                                                                : 'Delete category'
                                                        }
                                                        onClick={() => {
                                                            if (confirm(`Delete "${category.name}"?`)) {
                                                                router.delete(`/admin/categories/${category.slug}`, {
                                                                    preserveScroll: true,
                                                                });
                                                            }
                                                        }}
                                                        className="text-[#b45443] hover:underline disabled:cursor-not-allowed disabled:text-[var(--color-muted)]/40 disabled:no-underline"
                                                    >
                                                        Delete
                                                    </button>
                                                </div>
                                            </td>
                                        </tr>
                                    );
                                })
                            )}
                        </tbody>
                    </table>
                </div>

                <Pagination paginator={categories} />
            </div>
        </AdminLayout>
    );
}
