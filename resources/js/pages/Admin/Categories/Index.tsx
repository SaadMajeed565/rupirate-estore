import { Head, Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, primaryButtonClass, filterSelectClass } from '../../../components/admin/FormField';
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

    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/categories', { action, ids }, { preserveScroll: true });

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

            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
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
                                className={`${filterSelectClass}`}
                            >
                                <option value="">All statuses</option>
                                <option value="active">Active</option>
                                <option value="inactive">Inactive</option>
                            </select>
                            <select
                                value={filters.sort ?? 'name'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${filterSelectClass}`}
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

                <DataGrid
                    id="admin-categories"
                    rows={categories.data}
                    rowId={(category) => category.id}
                    emptyTitle="No categories found"
                    emptyHint={
                        filters.q || filters.status
                            ? 'Try changing your search or filters.'
                            : 'Create categories to organize your catalog.'
                    }
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'categories.csv',
                                    categories.data.filter((c) => ids.includes(c.id)),
                                    [
                                        { label: 'Name', value: (c) => c.name },
                                        { label: 'Slug', value: (c) => c.slug },
                                        { label: 'Products', value: (c) => c.products_count ?? 0 },
                                        { label: 'Status', value: (c) => (c.is_active ? 'Active' : 'Inactive') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'category',
                            label: 'Category',
                            sortValue: (c) => c.name,
                            render: (c) => (
                                <div className="flex items-center gap-3">
                                    <div className="hidden h-10 w-10 shrink-0 overflow-hidden rounded-[2px] bg-sand sm:block">
                                        {c.image_url ? (
                                            <img
                                                src={c.image_url}
                                                alt={c.name}
                                                className="h-full w-full object-cover"
                                            />
                                        ) : (
                                            <span className="flex h-full w-full items-center justify-center font-serif text-lg text-[var(--color-muted)]">
                                                {c.name.charAt(0)}
                                            </span>
                                        )}
                                    </div>
                                    <div>
                                        <p className="font-medium text-[var(--color-ink)]">{c.name}</p>
                                        {c.description && (
                                            <p className="mt-0.5 line-clamp-1 max-w-xs text-xs text-[var(--color-muted)]">
                                                {c.description}
                                            </p>
                                        )}
                                    </div>
                                </div>
                            ),
                        },
                        {
                            key: 'slug',
                            label: 'Slug',
                            hideOnMobile: true,
                            sortValue: (c) => c.slug,
                            render: (c) => <span className="text-xs text-[var(--color-muted)]">/{c.slug}</span>,
                        },
                        {
                            key: 'products',
                            label: 'Products',
                            hideOnMobile: true,
                            sortValue: (c) => c.products_count ?? 0,
                            render: (c) => {
                                const count = c.products_count ?? 0;
                                return (
                                    <Link
                                        href={`/admin/products?category=${c.id}`}
                                        className="text-[var(--color-moss)] underline-offset-4 hover:underline"
                                    >
                                        {count} {count === 1 ? 'product' : 'products'}
                                    </Link>
                                );
                            },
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
                            render: (c) => {
                                const count = c.products_count ?? 0;
                                return (
                                    <div className="flex items-center justify-end gap-3 text-xs">
                                        <Link
                                            href={`/admin/categories/${c.slug}/edit`}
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
                                                if (confirm(`Delete "${c.name}"?`)) {
                                                    router.delete(`/admin/categories/${c.slug}`, {
                                                        preserveScroll: true,
                                                    });
                                                }
                                            }}
                                            className="text-danger hover:underline disabled:cursor-not-allowed disabled:text-[var(--color-muted)]/40 disabled:no-underline"
                                        >
                                            Delete
                                        </button>
                                    </div>
                                );
                            },
                        },
                    ]}
                />
                {categories.data.length === 0 && (
                    <div className="flex justify-center border-t border-[var(--color-line)] px-6 py-4">
                        <Link href="/admin/categories/create" className={primaryButtonClass}>
                            <span className="inline-flex items-center gap-1.5">
                                <Plus size={15} strokeWidth={1.9} />
                                New category
                            </span>
                        </Link>
                    </div>
                )}

                <Pagination paginator={categories} />
            </div>
        </AdminLayout>
    );
}
