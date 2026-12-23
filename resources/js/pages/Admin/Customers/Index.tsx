import { Head, Link, router } from '@inertiajs/react';
import { ArrowRight } from 'lucide-react';
import { useState } from 'react';
import Pagination from '../../../components/Pagination';
import DataGrid from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { inputClass, selectClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { customersTabs } from '../../../components/admin/hubs';
import { formatDateShort } from '../../../lib/date';
import type { Customer, Paginator } from '../../../types';

type Filters = { q: string; role: string; sort: string };
type Props = { customers: Paginator<Customer>; filters: Filters };

function initials(name: string): string {
    return name
        .split(' ')
        .map((part) => part.charAt(0))
        .slice(0, 2)
        .join('')
        .toUpperCase();
}

export default function AdminCustomers({ customers, filters }: Props) {
    const [q, setQ] = useState(filters.q ?? '');

    function navigate(overrides: { q?: string; role?: string; sort?: string }) {
        const next = {
            q: overrides.q ?? q,
            role: overrides.role ?? filters.role ?? '',
            sort: overrides.sort ?? filters.sort ?? 'newest',
        };
        const params: Record<string, string> = {};
        if (next.q.trim()) params.q = next.q.trim();
        if (next.role) params.role = next.role;
        if (next.sort && next.sort !== 'newest') params.sort = next.sort;
        router.get('/admin/customers', params, { preserveState: true, preserveScroll: true, replace: true });
    }

    function submitSearch(e: React.FormEvent) {
        e.preventDefault();
        navigate({ q });
    }

    return (
        <AdminLayout title="Customers" active="customers">
            <AdminTabs tabs={customersTabs} active="customers" label="Customers" />
            <Head title="Admin Customers" />

            <div className="rounded-[2px] border border-[var(--color-line)] bg-surface">
                <div className="border-b border-[var(--color-line)] px-6 py-5">
                    <div className="flex flex-col gap-4 xl:flex-row xl:items-center xl:justify-between">
                        <form onSubmit={submitSearch} className="flex w-full max-w-md gap-2">
                            <input
                                value={q}
                                onChange={(e) => setQ(e.target.value)}
                                placeholder="Search by name or email..."
                                className={`${inputClass} py-2.5`}
                            />
                            <button className="rounded-full bg-[var(--color-ink)] px-5 py-2.5 text-sm font-medium text-white">
                                Search
                            </button>
                        </form>
                        <div className="flex flex-wrap items-center gap-2">
                            <select
                                value={filters.role ?? ''}
                                onChange={(e) => navigate({ role: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="">All roles</option>
                                <option value="customer">Customers</option>
                                <option value="admin">Admins</option>
                            </select>
                            <select
                                value={filters.sort ?? 'newest'}
                                onChange={(e) => navigate({ sort: e.target.value })}
                                className={`${selectClass} w-auto`}
                            >
                                <option value="newest">Newest first</option>
                                <option value="oldest">Oldest first</option>
                                <option value="name">Name A–Z</option>
                                <option value="orders">Most orders</option>
                            </select>
                            {(filters.q || filters.role) && (
                                <button
                                    type="button"
                                    onClick={() => {
                                        setQ('');
                                        router.get(
                                            '/admin/customers',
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
                    id="admin-customers"
                    rows={customers.data}
                    rowId={(customer) => customer.id}
                    emptyTitle="No customers found"
                    emptyHint={
                        filters.q || filters.role
                            ? 'Try changing your search or filters.'
                            : 'Registered users will appear here.'
                    }
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) => {
                                window.location.href = `/admin/customers/bulk-export?ids=${ids.join(',')}`;
                            },
                        },
                        {
                            value: 'delete',
                            label: 'Delete (admins kept)',
                            confirm:
                                'Delete {count} selected customers? Admin accounts are kept. This cannot be undone.',
                            run: (ids) =>
                                router.post(
                                    '/admin/customers/bulk',
                                    { action: 'delete', ids },
                                    { preserveScroll: true },
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'customer',
                            label: 'Customer',
                            sortValue: (c) => c.name,
                            render: (c) => (
                                <div className="flex items-center gap-3">
                                    <span className="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-sand text-xs font-medium text-[var(--color-muted)]">
                                        {initials(c.name)}
                                    </span>
                                    <div className="min-w-0">
                                        <Link
                                            href={`/admin/customers/${c.id}`}
                                            className="font-medium text-[var(--color-ink)] underline-offset-4 hover:text-[var(--color-moss)] hover:underline"
                                        >
                                            {c.name}
                                        </Link>
                                        <p className="mt-0.5 truncate text-xs text-[var(--color-muted)]">{c.email}</p>
                                    </div>
                                </div>
                            ),
                        },
                        {
                            key: 'role',
                            label: 'Role',
                            sortValue: (c) => c.role,
                            render: (c) => (
                                <StatusBadge tone={c.role === 'admin' ? 'moss' : 'slate'}>{c.role}</StatusBadge>
                            ),
                        },
                        {
                            key: 'orders',
                            label: 'Orders',
                            sortValue: (c) => c.orders_count ?? 0,
                            render: (c) => <span className="text-[var(--color-muted)]">{c.orders_count ?? 0}</span>,
                        },
                        {
                            key: 'joined',
                            label: 'Joined',
                            sortValue: (c) => c.created_at ?? '',
                            render: (c) => (
                                <span className="text-xs text-[var(--color-muted)]">
                                    {formatDateShort(c.created_at)}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (c) => (
                                <Link
                                    href={`/admin/customers/${c.id}`}
                                    className="text-xs font-medium text-[var(--color-moss)] hover:underline"
                                >
                                    <span className="inline-flex items-center gap-1">
                                        View customer <ArrowRight size={13} strokeWidth={1.8} />
                                    </span>
                                </Link>
                            ),
                        },
                    ]}
                />

                <Pagination paginator={customers} />
            </div>
        </AdminLayout>
    );
}
