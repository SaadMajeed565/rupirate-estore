import { router } from '@inertiajs/react';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminTabs from '../../../components/admin/AdminTabs';
import { customersTabs } from '../../../components/admin/hubs';
import { formatDateShort } from '../../../lib/date';
import type { DeletionRequest } from '../../../types';

export default function Index({ requests }: { requests: DeletionRequest[] }) {
    function review(request: DeletionRequest, status: string) {
        const message =
            status === 'approved'
                ? 'Approve deletion? Personal data is anonymized immediately and cannot be undone.'
                : 'Reject this deletion request?';
        if (!confirm(message)) return;
        router.post(`/admin/deletion-requests/${request.id}`, { status }, { preserveScroll: true });
    }
    return (
        <AdminLayout title="Customers" active="customers">
            <AdminTabs tabs={customersTabs} active="deletion-requests" label="Customers" />
            <div className="mb-6">
                <h2 className="font-serif text-2xl">Account deletion requests</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Approving anonymizes the customer and their order contact details. Order totals stay for accounting.
                </p>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-deletion-requests"
                    rows={requests}
                    rowId={(request) => request.id}
                    searchText={(request) =>
                        `${request.customer_name ?? ''} ${request.customer_email ?? ''} ${request.reason ?? ''} ${request.status}`
                    }
                    searchPlaceholder="Search requests..."
                    pageSize={25}
                    emptyTitle="No deletion requests"
                    massActions={[
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'deletion-requests.csv',
                                    requests.filter((request) => ids.includes(request.id)),
                                    [
                                        { label: 'ID', value: (request) => request.id },
                                        {
                                            label: 'Customer',
                                            value: (request) => request.customer_name ?? `Customer #${request.user_id}`,
                                        },
                                        { label: 'Email', value: (request) => request.customer_email ?? '' },
                                        { label: 'Status', value: (request) => request.status },
                                        { label: 'Reason', value: (request) => request.reason ?? '' },
                                        { label: 'Requested', value: (request) => request.created_at ?? '' },
                                        { label: 'Reviewed', value: (request) => request.reviewed_at ?? '' },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'customer',
                            label: 'Customer',
                            sortValue: (request) => request.customer_name ?? '',
                            render: (request) => (
                                <div className="min-w-0">
                                    <p className="font-medium">
                                        {request.customer_name ?? `Customer #${request.user_id}`}
                                    </p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{request.customer_email}</p>
                                    {request.reason && (
                                        <p className="mt-2 text-sm text-[var(--color-muted)]">“{request.reason}”</p>
                                    )}
                                </div>
                            ),
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (request) => request.status,
                            render: (request) => (
                                <StatusBadge
                                    tone={
                                        request.status === 'pending'
                                            ? 'amber'
                                            : request.status === 'approved'
                                              ? 'moss'
                                              : 'slate'
                                    }
                                >
                                    {request.status}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'requested',
                            label: 'Requested',
                            hideOnMobile: true,
                            sortValue: (request) => request.created_at ?? '',
                            render: (request) => (
                                <span className="text-xs text-[var(--color-muted)]">
                                    {request.created_at ? formatDateShort(request.created_at) : '—'}
                                </span>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (request) =>
                                request.status === 'pending' ? (
                                    <div className="flex items-center justify-end gap-2">
                                        <button
                                            type="button"
                                            onClick={() => review(request, 'approved')}
                                            className={secondaryButtonClass}
                                        >
                                            Approve &amp; anonymize
                                        </button>
                                        <button
                                            type="button"
                                            onClick={() => review(request, 'rejected')}
                                            className={secondaryButtonClass}
                                        >
                                            Reject
                                        </button>
                                    </div>
                                ) : null,
                        },
                    ]}
                />
            </div>
        </AdminLayout>
    );
}
