import { router } from '@inertiajs/react';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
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
        <AdminLayout title="Deletion requests" active="deletion-requests">
            <div className="mb-6">
                <h2 className="font-serif text-2xl">Account deletion requests</h2>
                <p className="mt-1 text-sm text-[var(--color-muted)]">
                    Approving anonymizes the customer and their order contact details. Order totals stay for accounting.
                </p>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                {requests.length === 0 ? (
                    <p className="px-6 py-14 text-center text-sm text-[var(--color-muted)]">No deletion requests.</p>
                ) : (
                    <ul>
                        {requests.map((request) => (
                            <li key={request.id} className="flex flex-wrap items-center gap-4 border-t border-[var(--color-line)] px-6 py-5 first:border-t-0">
                                <div className="min-w-0 flex-1">
                                    <p className="font-medium">{request.customer_name ?? `Customer #${request.user_id}`}</p>
                                    <p className="mt-0.5 text-xs text-[var(--color-muted)]">{request.customer_email}</p>
                                    {request.reason && <p className="mt-2 text-sm text-[var(--color-muted)]">“{request.reason}”</p>}
                                </div>
                                <StatusBadge tone={request.status === 'pending' ? 'amber' : request.status === 'approved' ? 'moss' : 'slate'}>
                                    {request.status}
                                </StatusBadge>
                                {request.status === 'pending' && (
                                    <div className="flex gap-2">
                                        <button type="button" onClick={() => review(request, 'approved')} className={secondaryButtonClass}>Approve &amp; anonymize</button>
                                        <button type="button" onClick={() => review(request, 'rejected')} className={secondaryButtonClass}>Reject</button>
                                    </div>
                                )}
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AdminLayout>
    );
}
