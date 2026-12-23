import { Link, router } from '@inertiajs/react';
import { Plus } from 'lucide-react';
import Pagination from '../../../../components/Pagination';
import DataGrid from '../../../../components/admin/DataGrid';
import StatusBadge from '../../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass } from '../../../../components/admin/FormField';
import AdminLayout from '../../../../layouts/AdminLayout';
import AdminTabs from '../../../../components/admin/AdminTabs';
import { emailTabs } from '../../../../components/admin/hubs';
import { formatDateShort } from '../../../../lib/date';
import type { NewsletterSubscriber, Paginator } from '../../../../types';

const tone = (status: string) =>
    (status === 'subscribed' ? 'moss' : status === 'pending' ? 'amber' : 'slate') as 'moss' | 'amber' | 'slate';

export default function Index({ subscribers }: { subscribers: Paginator<NewsletterSubscriber> }) {
    return (
        <AdminLayout
            title="Email"
            active="email"
            actions={
                <Link href="/admin/marketing/subscribers/create" className={primaryButtonClass}>
                    <span className="inline-flex items-center gap-1.5">
                        <Plus size={15} strokeWidth={1.9} />
                        New subscriber
                    </span>
                </Link>
            }
        >
            <AdminTabs tabs={emailTabs} active="audience" label="Email" />
            <div className="mb-6">
                <h2 className="font-serif text-2xl">Newsletter subscribers</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Storefront signups confirm by email (double opt-in) before any campaign is sent to them.
                </p>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-subscribers"
                    rows={subscribers.data}
                    rowId={(subscriber) => subscriber.id}
                    searchText={(s) => `${s.email} ${s.name || ''} ${s.status} ${s.source || ''}`}
                    searchPlaceholder="Search this page..."
                    emptyTitle="No subscribers yet"
                    emptyHint="Confirmed signups and admin-added subscribers appear here."
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) => {
                                window.location.href = `/admin/marketing/subscribers/bulk-export?ids=${ids.join(',')}`;
                            },
                        },
                        {
                            value: 'delete',
                            label: 'Delete selected',
                            confirm: 'Delete {count} selected subscribers?',
                            run: (ids) =>
                                router.post(
                                    '/admin/marketing/subscribers/bulk',
                                    { action: 'delete', ids },
                                    { preserveScroll: true },
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'email',
                            label: 'Email',
                            sortValue: (s) => s.email,
                            render: (s) => (
                                <div>
                                    <p className="font-medium">{s.email}</p>
                                    {s.name && <p className="mt-0.5 text-xs text-[var(--color-muted)]">{s.name}</p>}
                                </div>
                            ),
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (s) => s.status,
                            render: (s) => <StatusBadge tone={tone(s.status)}>{s.status}</StatusBadge>,
                        },
                        {
                            key: 'source',
                            label: 'Source',
                            sortValue: (s) => s.source || '',
                            render: (s) => <span className="text-[var(--color-muted)]">{s.source || '—'}</span>,
                        },
                        {
                            key: 'joined',
                            label: 'Joined',
                            sortValue: (s) => s.created_at || '',
                            render: (s) => (
                                <span className="text-xs text-[var(--color-muted)]">
                                    {formatDateShort(s.created_at)}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (s) => (
                                <div className="flex justify-end gap-3 text-xs">
                                    <Link
                                        href={`/admin/marketing/subscribers/${s.id}/edit`}
                                        className="font-medium text-[var(--color-moss)] hover:underline"
                                    >
                                        Edit
                                    </Link>
                                    <button
                                        type="button"
                                        onClick={() =>
                                            confirm(`Delete subscriber ${s.email}?`) &&
                                            router.delete(`/admin/marketing/subscribers/${s.id}`, {
                                                preserveScroll: true,
                                            })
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
                <Pagination paginator={subscribers} />
            </div>
        </AdminLayout>
    );
}
