import { Link, router } from '@inertiajs/react';
import Pagination from '../../../components/Pagination';
import DataGrid, { exportSelectionCsv } from '../../../components/admin/DataGrid';
import StatusBadge from '../../../components/admin/StatusBadge';
import { cardClass, primaryButtonClass, secondaryButtonClass } from '../../../components/admin/FormField';
import AdminLayout from '../../../layouts/AdminLayout';
import AdminDrawer from '../../../components/admin/AdminDrawer';
import PaymentMethodForm from '../../../components/admin/PaymentMethodForm';
import { useDrawer } from '../../../components/admin/useDrawer';
import type { Paginator, PaymentMethod } from '../../../types';

const BUILTIN = ['stripe', 'bank_transfer', 'cod', 'paddle'];

export default function Index({ methods }: { methods: Paginator<PaymentMethod> }) {
    const [drawer, setDrawer] = useDrawer(methods.data, (m) => String(m.id));
    function destroy(item: PaymentMethod) {
        if (!confirm(`Delete payment method "${item.title}"?`)) return;
        router.delete(`/admin/payments/${item.id}`, { preserveScroll: true });
    }
    const bulk = (action: string) => (ids: number[]) =>
        router.post('/admin/bulk/payment-methods', { action, ids }, { preserveScroll: true });
    return (
        <AdminLayout title="Payment methods" active="payments">
            <div className="mb-6 flex flex-col gap-4 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h2 className="font-serif text-2xl text-[var(--color-ink)]">Payment methods</h2>
                    <p className="mt-1 text-sm text-[var(--color-muted)]">
                        Enabled methods appear at checkout in this order. Offline orders stay pending until marked paid.
                    </p>
                </div>
                <button type="button" onClick={() => setDrawer('new')} className={primaryButtonClass}>
                    New offline method
                </button>
            </div>
            <div className={`${cardClass} overflow-hidden`}>
                <DataGrid
                    id="admin-payment-methods"
                    rows={methods.data}
                    rowId={(item) => item.id}
                    emptyTitle="No payment methods found"
                    emptyHint="Add an offline payment method to offer it at checkout."
                    massActions={[
                        { value: 'activate', label: 'Activate', run: bulk('activate') },
                        { value: 'deactivate', label: 'Deactivate', run: bulk('deactivate') },
                        {
                            value: 'export',
                            label: 'Export selected CSV',
                            run: (ids) =>
                                exportSelectionCsv(
                                    'payment-methods.csv',
                                    methods.data.filter((m) => ids.includes(m.id)),
                                    [
                                        { label: 'Title', value: (m) => m.title },
                                        { label: 'Code', value: (m) => m.code },
                                        { label: 'Kind', value: (m) => m.kind },
                                        { label: 'Status', value: (m) => (m.is_enabled ? 'Enabled' : 'Disabled') },
                                    ],
                                ),
                        },
                    ]}
                    columns={[
                        {
                            key: 'method',
                            label: 'Method',
                            sortValue: (m) => m.title,
                            render: (m) => (
                                <span className="font-medium">
                                    {m.title}
                                    <span className="block text-xs font-normal text-[var(--color-muted)]">
                                        {m.code}
                                    </span>
                                </span>
                            ),
                        },
                        {
                            key: 'kind',
                            label: 'Kind',
                            hideOnMobile: true,
                            sortValue: (m) => m.kind,
                            render: (m) => <span className="capitalize">{m.kind}</span>,
                        },
                        {
                            key: 'status',
                            label: 'Status',
                            sortValue: (m) => (m.is_enabled ? 'enabled' : 'disabled'),
                            render: (m) => (
                                <StatusBadge tone={m.is_enabled ? 'moss' : 'slate'}>
                                    {m.is_enabled ? 'Enabled' : 'Disabled'}
                                </StatusBadge>
                            ),
                        },
                        {
                            key: 'actions',
                            label: 'Actions',
                            align: 'right',
                            render: (m) => (
                                <div className="flex justify-end gap-2">
                                    <button type="button" onClick={() => setDrawer(m)} className={secondaryButtonClass}>
                                        Edit
                                    </button>
                                    {!BUILTIN.includes(m.code) && (
                                        <button
                                            type="button"
                                            className="inline-flex items-center justify-center rounded-[2px] border border-danger-line bg-surface px-3 py-2 text-sm font-medium text-danger hover:bg-danger-soft"
                                            onClick={() => destroy(m)}
                                        >
                                            Delete
                                        </button>
                                    )}
                                </div>
                            ),
                        },
                    ]}
                />
                <Pagination paginator={methods} />
            </div>
            <AdminDrawer
                title={drawer === 'new' || drawer === null ? 'New offline method' : `Edit ${drawer.title}`}
                open={drawer !== null}
                onClose={() => setDrawer(null)}
            >
                {drawer && (
                    <PaymentMethodForm
                        key={drawer === 'new' ? 'new' : drawer.id}
                        method={drawer === 'new' ? undefined : drawer}
                        onCancel={() => setDrawer(null)}
                    />
                )}
            </AdminDrawer>
        </AdminLayout>
    );
}
